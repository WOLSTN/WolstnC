use anyhow::Result;
use cranelift::codegen::ir::{Function, UserFuncName};
use cranelift::prelude::*;
use cranelift_module::{Module, Linkage};
use cranelift_object::{ObjectBuilder, ObjectModule};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tracing::info;
use wolstn_ir::Program;

use crate::internal::backend::types::create_signature;
use crate::internal::config::options::{CodegenOptions, Target};
use crate::internal::core::module_registry::ModuleRegistry;
use crate::internal::lower::function::FunctionLowerer;

pub struct Codegen {
    options: CodegenOptions,
}

impl Codegen {
    pub fn new(options: CodegenOptions) -> Self {
        Self { options }
    }

    pub fn compile(&self, program: &Program, output_path: &Path) -> Result<()> {
        let target = &self.options.target;
        info!(
            "codegen: compiling {} functions to {} (target: {})",
            program.functions.len(),
            output_path.display(),
            target
        );

        let triple = target.to_triple();
        let mut flag_builder = settings::builder();
        
        flag_builder.set("use_colocated_libcalls", "false")?;
        flag_builder.set("is_pic", "false")?;
        
        let opt_level = self.options.opt_level.to_cranelift();
        if opt_level != "none" {
            flag_builder.set("opt_level", opt_level)?;
        }

        let isa = if matches!(target, Target::Native) {
            cranelift_native::builder()
                .map_err(|e| anyhow::anyhow!("native builder failed: {}", e))?
                .finish(settings::Flags::new(flag_builder))?
        } else {
            cranelift::codegen::isa::lookup(triple)
                .map_err(|e| anyhow::anyhow!("target lookup failed: {:?}", e))?
                .finish(settings::Flags::new(flag_builder))?
        };

        let module_name = output_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("wolstn_module");

        let builder = ObjectBuilder::new(
            isa,
            module_name,
            cranelift_module::default_libcall_names(),
        )?;
        let mut module = ObjectModule::new(builder);

        let mut module_registry = ModuleRegistry::new();
        
        if let Some(std_path) = &self.options.std_path {
            module_registry.add_search_path(std_path.clone());
        }
        
        if let Ok(std_path) = std::env::var("WOLSTN_STD_PATH") {
            module_registry.add_search_path(PathBuf::from(std_path));
        }

        let imports = self.collect_imports(program);
        for (module_name, _) in &imports {
            if let Err(e) = module_registry.load_module(module_name) {
                tracing::warn!("failed to load module {}: {}", module_name, e);
            }
        }

        let types: HashMap<String, String> = program.types.iter()
            .map(|t| (t.id.clone(), t.kind.clone()))
            .collect();

        let mut string_literals: HashMap<String, cranelift_module::DataId> = HashMap::new();
        let mut local_funcs: HashMap<String, cranelift_module::FuncId> = HashMap::new();

        let has_toplevel = program.functions.iter().any(|f| f.name == "__wolstn_toplevel" && f.body.is_some());
        let has_user_main = program.functions.iter().any(|f| f.name == "__wolstn_user_main" && f.body.is_some());

        for func in &program.functions {
            if func.body.is_none() {
                continue;
            }

            if self.options.main_no_wtl && has_user_main {
                if func.name == "__wolstn_toplevel" || func.name == "main" {
                    continue;
                }
                if func.name == "__wolstn_user_main" {
                    let sig = create_signature(
                        &func.parameters
                            .iter()
                            .map(|p| p.r#type.clone().unwrap_or_default())
                            .collect::<Vec<_>>(),
                        func.return_type.as_deref(),
                    );
                    let func_id = module.declare_function("main", Linkage::Export, &sig)?;
                    local_funcs.insert("main".to_string(), func_id);
                    continue;
                }
            }

            let sig = create_signature(
                &func.parameters
                    .iter()
                    .map(|p| p.r#type.clone().unwrap_or_default())
                    .collect::<Vec<_>>(),
                func.return_type.as_deref(),
            );
            let func_id = module.declare_function(&func.name, Linkage::Export, &sig)?;
            local_funcs.insert(func.name.clone(), func_id);
        }

        for func in &program.functions {
            if func.body.is_none() {
                continue;
            }

            if self.options.main_no_wtl && has_user_main {
                if func.name == "__wolstn_toplevel" || func.name == "main" {
                    continue;
                }
                if func.name == "__wolstn_user_main" {
                    let mut renamed_func = func.clone();
                    renamed_func.name = "main".to_string();
                    self.compile_function(&mut module, &renamed_func, &mut string_literals, &module_registry, &imports, &local_funcs, &types)?;
                    continue;
                }
            }

            self.compile_function(&mut module, func, &mut string_literals, &module_registry, &imports, &local_funcs, &types)?;
        }

        let object = module.finish();
        let bytes = object.emit()?;

        fs::write(output_path, &bytes)?;

        info!("codegen: wrote object file to {}", output_path.display());
        Ok(())
    }

    fn collect_imports(&self, program: &Program) -> HashMap<String, Vec<String>> {
        let mut imports: HashMap<String, Vec<String>> = HashMap::new();
        
        for import in &program.imports {
            let module_name = import.module_path.clone();
            let spec_names: Vec<String> = import.specifiers.iter().map(|s| s.name.clone()).collect();
            
            imports.entry(module_name)
                .or_default()
                .extend(spec_names);
        }
        
        for (module_name, specs) in &imports {
            info!("import from {}: {:?}", module_name, specs);
        }
        
        imports
    }

    fn compile_function(
        &self,
        module: &mut ObjectModule,
        func: &wolstn_ir::Function,
        string_literals: &mut HashMap<String, cranelift_module::DataId>,
        module_registry: &ModuleRegistry,
        imports: &HashMap<String, Vec<String>>,
        local_funcs: &HashMap<String, cranelift_module::FuncId>,
        types: &HashMap<String, String>,
    ) -> Result<()> {
        let func_id = local_funcs.get(&func.name).copied();

        let sig = create_signature(
            &func.parameters
                .iter()
                .map(|p| p.r#type.clone().unwrap_or_default())
                .collect::<Vec<_>>(),
            func.return_type.as_deref(),
        );

        let mut ctx = module.make_context();
        ctx.func = Function::with_name_signature(UserFuncName::user(0, func_id.unwrap().as_u32()), sig.clone());

        {
            let mut builder_context = FunctionBuilderContext::new();
            let mut builder = FunctionBuilder::new(&mut ctx.func, &mut builder_context);

            let entry_block = builder.create_block();
            builder.append_block_params_for_function_params(entry_block);
            builder.switch_to_block(entry_block);
            builder.seal_block(entry_block);

            FunctionLowerer::new(module, string_literals, module_registry, imports, local_funcs, types).lower(&mut builder, func)?;

            builder.finalize();
        }

        match module.define_function(func_id.unwrap(), &mut ctx) {
            Ok(()) => {}
            Err(e) => {
                tracing::error!("failed to define function {}: {:?}", func.name, e);
                return Err(anyhow::anyhow!("Compilation error: {:?}", e));
            }
        }
        module.clear_context(&mut ctx);

        info!("compiled function: {}", func.name);
        Ok(())
    }
}
