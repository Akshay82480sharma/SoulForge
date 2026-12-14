use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(version, about = "Manage local SoulForge workspaces")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new workspace under an existing parent directory
    Init {
        #[arg(default_value = "workspace")]
        path: PathBuf,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Init { path } => match soulforge_core::init_workspace(&path) {
            Ok(()) => {
                println!("Created workspace at {}", path.display());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("Cannot create workspace at {}: {error}", path.display());
                ExitCode::FAILURE
            }
        },
    }
}
