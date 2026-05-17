use anyhow::Result;
use cranelift::codegen::ir::{Function, UserFuncName};
use cranelift::prelude::*;
use cranelift_module::{Module, Linkage};
use cranelift_object::{ObjectBuilder, ObjectModule};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tracing::info;
use wolstn_ir::Program;

use crate::internal::backend::types::create_signature;
use crate::internal::config::options::{CodegenOptions, Target};
use crate::internal::lower::function::FunctionLowerer;

pub struct Codegen {
    options: CodegenOptions,
}

#[derive(Clone)]
pub struct RuntimeDecls {
    pub console_log: Option<cranelift_module::FuncId>,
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

        let rt_decls = if target.needs_runtime() {
            self.declare_runtime(&mut module)?
        } else {
            RuntimeDecls { console_log: None }
        };

        let mut string_literals: HashMap<String, cranelift_module::DataId> = HashMap::new();

        for func in &program.functions {
            if func.body.is_some() {
                self.compile_function(&mut module, func, &rt_decls, &mut string_literals)?;
            }
        }

        let object = module.finish();
        let bytes = object.emit()?;

        fs::write(output_path, &bytes)?;

        info!("codegen: wrote object file to {}", output_path.display());
        Ok(())
    }

    fn declare_runtime(&self, module: &mut ObjectModule) -> Result<RuntimeDecls> {
        let sig = {
            let mut sig = module.make_signature();
            sig.params.push(AbiParam::new(types::I64));
            sig.params.push(AbiParam::new(types::I64));
            sig
        };

        let console_log = module.declare_function(
            "wolstn_rt_console_log",
            Linkage::Import,
            &sig,
        )?;

        Ok(RuntimeDecls {
            console_log: Some(console_log),
        })
    }

    fn compile_function(
        &self,
        module: &mut ObjectModule,
        func: &wolstn_ir::Function,
        rt_decls: &RuntimeDecls,
        string_literals: &mut HashMap<String, cranelift_module::DataId>,
    ) -> Result<()> {
        let sig = create_signature(
            &func.parameters
                .iter()
                .map(|p| p.r#type.clone().unwrap_or_default())
                .collect::<Vec<_>>(),
            func.return_type.as_deref(),
        );

        let func_id = module.declare_function(&func.name, Linkage::Export, &sig)?;

        let mut ctx = module.make_context();
        ctx.func = Function::with_name_signature(UserFuncName::user(0, func_id.as_u32()), sig.clone());

        {
            let mut builder_context = FunctionBuilderContext::new();
            let mut builder = FunctionBuilder::new(&mut ctx.func, &mut builder_context);

            let entry_block = builder.create_block();
            builder.append_block_params_for_function_params(entry_block);
            builder.switch_to_block(entry_block);
            builder.seal_block(entry_block);

            FunctionLowerer::new(module, rt_decls, string_literals).lower(&mut builder, func)?;

            builder.finalize();
        }

        module.define_function(func_id, &mut ctx)?;
        module.clear_context(&mut ctx);

        info!("compiled function: {}", func.name);
        Ok(())
    }
}
