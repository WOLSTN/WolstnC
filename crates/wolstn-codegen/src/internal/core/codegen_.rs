use anyhow::Result;
use cranelift::codegen::ir::{Function, UserFuncName};
use cranelift::prelude::*;
use cranelift_module::Module;
use cranelift_object::{ObjectBuilder, ObjectModule};
use std::fs;
use std::path::Path;
use target_lexicon::Triple;
use tracing::info;
use wolstn_ir::Program;

use crate::internal::backend::types::create_signature;
use crate::internal::config::options::CodegenOptions;
use crate::internal::lower::function::FunctionLowerer;

pub struct Codegen {
    options: CodegenOptions,
}

impl Codegen {
    pub fn new(options: CodegenOptions) -> Self {
        Self { options }
    }

    pub fn compile(&self, program: &Program, output_path: &Path) -> Result<()> {
        info!("codegen: compiling {} functions to {}", program.functions.len(), output_path.display());

        let _triple = Triple::host();
        let mut flag_builder = settings::builder();
        flag_builder.set("use_colocated_libcalls", "false")?;
        flag_builder.set("is_pic", "false")?;
        
        let isa_builder = cranelift_native::builder()
            .map_err(|e| anyhow::anyhow!("native builder failed: {}", e))?;
        let isa = isa_builder.finish(settings::Flags::new(flag_builder))?;

        let builder = ObjectBuilder::new(
            isa,
            output_path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("wolstn_module"),
            cranelift_module::default_libcall_names(),
        )?;
        let mut module = ObjectModule::new(builder);

        for func in &program.functions {
            if func.body.is_some() {
                self.compile_function(&mut module, func)?;
            }
        }

        let object = module.finish();
        let bytes = object.emit()?;
        fs::write(output_path, &bytes)?;
        
        info!("codegen: wrote object file to {}", output_path.display());
        Ok(())
    }

    fn compile_function(
        &self,
        module: &mut ObjectModule,
        func: &wolstn_ir::Function,
    ) -> Result<()> {
        let sig = create_signature(
            &func.parameters.iter().map(|p| p.r#type.clone().unwrap_or_default()).collect::<Vec<_>>(),
            func.return_type.as_deref(),
        );

        let func_id = module.declare_function(
            &func.name,
            cranelift_module::Linkage::Export,
            &sig,
        )?;

        let mut ctx = module.make_context();
        ctx.func = Function::with_name_signature(
            UserFuncName::user(0, func_id.as_u32()),
            sig.clone(),
        );

        {
            let mut builder_context = FunctionBuilderContext::new();
            let mut builder = FunctionBuilder::new(&mut ctx.func, &mut builder_context);

            let entry_block = builder.create_block();
            builder.append_block_params_for_function_params(entry_block);
            builder.switch_to_block(entry_block);
            builder.seal_block(entry_block);

            FunctionLowerer::new().lower(&mut builder, func)?;

            builder.finalize();
        }

        module.define_function(func_id, &mut ctx)?;
        module.clear_context(&mut ctx);

        info!("compiled function: {}", func.name);
        Ok(())
    }
}
