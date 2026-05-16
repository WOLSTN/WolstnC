use anyhow::Result;
use std::path::Path;
use tracing::info;
use wolstn_ir::Program;

use crate::internal::config::options::CodegenOptions;

pub struct Codegen {
    #[allow(dead_code)]
    options: CodegenOptions,
}

impl Codegen {
    pub fn new(options: CodegenOptions) -> Self {
        Self { options }
    }

    pub fn generate(&self, _program: &Program) -> Result<()> {
        info!("codegen: generating code (stub)");
        Ok(())
    }

    pub fn write_object(&self, _path: &Path) -> Result<()> {
        info!("codegen: writing object file (stub)");
        Ok(())
    }
}
