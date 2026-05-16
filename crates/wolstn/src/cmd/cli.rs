use clap::Parser;
use std::path::PathBuf;
use tracing::Level;

#[derive(Parser, Debug)]
#[command(name = "wolstnc", about = "Wolstn native compiler", version)]
pub struct Args {
    #[arg(short, long, help = "Input .wir file")]
    pub input: Option<PathBuf>,

    #[arg(short, long, help = "Output file path")]
    pub output: Option<PathBuf>,

    #[arg(long, help = "Optimization level", default_value = "0")]
    pub opt: String,

    #[arg(long, help = "Verbose output")]
    pub verbose: bool,
}

impl Args {
    pub fn log_level(&self) -> Level {
        if self.verbose {
            Level::DEBUG
        } else {
            Level::INFO
        }
    }
}
