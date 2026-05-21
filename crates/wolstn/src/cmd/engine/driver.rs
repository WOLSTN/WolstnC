use anyhow::Result;
use std::path::PathBuf;
use tracing::info;
use wolstn_codegen::{Codegen, CodegenOptions, OptLevel, Target};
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
        if self.args.list_targets {
            crate::cmd::parser::cli::list_targets();
            return Ok(());
        }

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

        let output = self.args.output.clone().unwrap_or_else(|| {
            let stem = input
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output");
            PathBuf::from(format!("{}.o", stem))
        });

        let target = self.args.parse_target().map_err(|e| anyhow::anyhow!("{}", e))?;
        let opt_level = self.args.parse_opt_level().map_err(|e| anyhow::anyhow!("{}", e))?;

        info!("target: {}", target);
        info!("optimization: {:?}", opt_level);

        let std_path = std::env::var("WOLSTN_STD_PATH").ok().map(PathBuf::from).unwrap_or_else(|| {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_else(|| PathBuf::from("."));
            let path = exe_dir.join("metadata");
            info!("std_path: {:?}", path);
            path
        });

        let opts = CodegenOptions {
            target,
            opt_level,
            output_path: Some(output.clone()),
            std_path: Some(std_path),
            main_no_wtl: self.args.main_no_wtl,
        };

        let codegen = Codegen::new(opts);
        codegen.compile(&program, &output)?;

        info!("done");
        Ok(())
    }
}
