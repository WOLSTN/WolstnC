use clap::Parser;
use tracing::error;

mod cmd;

use cmd::engine::driver::Driver;
use cmd::parser::cli::Args;

fn main() {
    let args = Args::parse();

    let subscriber = tracing_subscriber::fmt()
        .with_max_level(args.log_level())
        .finish();
    tracing::subscriber::set_global_default(subscriber).ok();

    if let Err(e) = Driver::new(args).run() {
        error!("error: {e}");
        std::process::exit(1);
    }
}
