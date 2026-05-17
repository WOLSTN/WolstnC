use anyhow::Result;
use cranelift::codegen::ir::{Function, UserFuncName};
use cranelift::prelude::*;
use cranelift_module::{FuncId, Module};
use tracing::debug;

pub struct Backend<'a, M: Module> {
    module: &'a mut M,
    builder_context: FunctionBuilderContext,
}

impl<'a, M: Module> Backend<'a, M> {
    pub fn new(module: &'a mut M) -> Self {
        Self {
            module,
            builder_context: FunctionBuilderContext::new(),
        }
    }

    pub fn declare_function(&mut self, name: &str, sig: Signature) -> Result<FuncId> {
        let func_id = self.module
            .declare_function(name, cranelift_module::Linkage::Export, &sig)?;
        debug!("declared function: {} -> {:?}", name, func_id);
        Ok(func_id)
    }

    pub fn define_function(
        &mut self,
        func_id: FuncId,
        sig: Signature,
        build_body: impl FnOnce(&mut FunctionBuilder),
    ) -> Result<()> {
        let mut ctx = self.module.make_context();
        ctx.func = Function::with_name_signature(
            UserFuncName::user(0, func_id.as_u32()),
            sig,
        );

        {
            let mut builder = FunctionBuilder::new(&mut ctx.func, &mut self.builder_context);
            build_body(&mut builder);
            builder.finalize();
        }

        self.module.define_function(func_id, &mut ctx)?;
        self.module.clear_context(&mut ctx);
        debug!("defined function: {:?}", func_id);
        Ok(())
    }
}
