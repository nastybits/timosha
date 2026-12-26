#[cfg(test)]
mod tests;

use clap::{Parser, Subcommand};

#[derive(Parser)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    #[command(subcommand)]
    Profile(ProfileCommands),
}

#[derive(Subcommand)]
pub(crate) enum ProfileCommands {
    Validate { raw: String },
}
