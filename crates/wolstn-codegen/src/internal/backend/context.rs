use cranelift::prelude::*;
use cranelift_module::Module;
use std::marker::PhantomData;

pub struct CodegenContext<M: Module> {
    pub module: M,
    _marker: PhantomData<M>,
}

impl<M: Module> CodegenContext<M> {
    pub fn new(module: M) -> Self {
        Self {
            module,
            _marker: PhantomData,
        }
    }
}
