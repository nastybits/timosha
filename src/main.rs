pub mod cli;

use cli::{Cli, Commands, ProfileCommands};
use std::process::ExitCode;
use timosha::profile::ProfileId;

use clap::Parser;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Commands::Profile(ProfileCommands::Validate { raw }) => validate_profile(&raw),
    }
}

fn validate_profile(raw: &str) -> ExitCode {
    let id = ProfileId::parse(raw);
    match id {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
