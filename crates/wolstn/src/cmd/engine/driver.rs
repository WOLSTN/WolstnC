use anyhow::Result;
use tracing::info;
use wolstn_codegen::{Codegen, CodegenOptions};
use wolstn_ir::Program;

use crate::cmd::parser::cli::Args;

pub struct Driver {
    args: Args,
}

impl Driver {
    pub fn new(args: Args) -> Self {
        Self { args }
    }

    pub fn run(&self) -> Result<()> {
        info!("wolstnc v0.1.0");

        let input = self
            .args
            .input
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("no input file specified (-i)"))?;
        info!("reading IR from: {}", input.display());

        let data = std::fs::read(input)?;
        let program = Program::from_json(&data)?;

        info!(
            "loaded: {} types, {} symbols, {} sigs, {} classes, {} functions",
            program.types.len(),
            program.symbols.len(),
            program.signatures.len(),
            program.classes.len(),
            program.functions.len()
        );

        let opts = CodegenOptions {
            output_path: self.args.output.clone(),
            ..Default::default()
        };
        let codegen = Codegen::new(opts);
        codegen.generate(&program)?;

        info!("done");
        Ok(())
    }
}
