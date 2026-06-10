mod commands;
mod store;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "phealth", about = "Local-first personal health tracker")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Initialize the phealth store by indexing ontologies
    Init {
        /// Path to the directory containing foodon.owl and exmo.owl
        #[arg(long, default_value = "ontologies")]
        ontologies: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Init { ontologies } => commands::init::run(&ontologies),
    }
}
