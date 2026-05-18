use clap::Parser;
use std::path::PathBuf;
use tracing::Level;
use wolstn_codegen::Target;

#[derive(Parser, Debug)]
#[command(name = "wolstnc", about = "Wolstn native compiler", version)]
pub struct Args {
    #[arg(short, long, help = "Input .wir file")]
    pub input: Option<PathBuf>,

    #[arg(short, long, help = "Output file path")]
    pub output: Option<PathBuf>,

    #[arg(long, help = "Target platform", default_value = "native")]
    pub target: String,

    #[arg(long, help = "Optimization level (0-3)", default_value = "0")]
    pub opt: String,

    #[arg(long, help = "Verbose output")]
    pub verbose: bool,

    #[arg(long, help = "List available targets")]
    pub list_targets: bool,

    #[arg(long, help = "Use main as entry point, ignore __wolstn_toplevel")]
    pub main_no_wtl: bool,
}

impl Args {
    pub fn log_level(&self) -> Level {
        if self.verbose {
            Level::DEBUG
        } else {
            Level::INFO
        }
    }

    pub fn parse_target(&self) -> Result<Target, String> {
        self.target.parse()
    }

    pub fn parse_opt_level(&self) -> Result<wolstn_codegen::OptLevel, String> {
        self.opt.parse()
    }
}

pub fn list_targets() {
    println!("Available targets:");
    println!("");
    println!("  native              - Compile for the host machine");
    println!("");
    println!("Desktop platforms:");
    println!("  x86_64-linux        - Linux x86_64");
    println!("  x86_64-windows      - Windows x86_64 (MSVC)");
    println!("  x86_64-macos        - macOS x86_64");
    println!("  aarch64-linux       - Linux ARM64");
    println!("  aarch64-macos       - macOS ARM64 (Apple Silicon)");
    println!("  riscv64-linux       - Linux RISC-V 64-bit");
    println!("");
    println!("Web:");
    println!("  wasm32              - WebAssembly 32-bit");
    println!("");
    println!("Bare metal (embedded):");
    println!("  bare-arm-<name>     - ARM 32-bit bare metal");
    println!("  bare-aarch64-<name> - ARM 64-bit bare metal");
    println!("  bare-riscv32-<name> - RISC-V 32-bit bare metal");
    println!("  bare-riscv64-<name> - RISC-V 64-bit bare metal");
    println!("  bare-x86_64-<name>  - x86_64 bare metal");
    println!("");
    println!("Examples:");
    println!("  wolstnc -i hello.wir -o hello.o --target x86_64-linux");
    println!("  wolstnc -i hello.wir -o hello.o --target wasm32");
    println!("  wolstnc -i hello.wir -o hello.o --target bare-riscv64-none");
}
