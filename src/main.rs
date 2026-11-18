pub mod algorithms;
pub mod benchmarking;
pub mod config;
pub mod display;
pub mod domain;
pub mod macros;
pub mod random;

use clap::{Parser, Subcommand};
use std::error::Error;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    name: Option<String>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    Benchmark {
        rounds: u16,
    },
    Simulate {
        algo: String,
        #[arg(short, long)]
        size: u16,
    },
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Benchmark { rounds } => benchmarking::cli::main(rounds),
        Commands::Simulate { algo, size } => display::cli::main(algo, size),
    }
}
