#![forbid(unsafe_code)]

use clap::Parser;
use shadcn_dioxus_cli::cli::Cli;
use shadcn_dioxus_cli::commands::dispatch;

fn main() {
    let cli = Cli::parse();
    if let Err(err) = dispatch(cli) {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}
