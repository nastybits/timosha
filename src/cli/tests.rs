use super::{Cli, Commands, ProfileCommands};
use clap::Parser;

#[test]
fn cli_accepts_profile_validate() {
    let args = ["timosha", "profile", "validate", "dima"];
    let res = Cli::try_parse_from(args);
    let cli = res.expect("Команда должна успешно пройти разбор");

    match cli.command {
        Commands::Profile(ProfileCommands::Validate { raw }) => {
            assert_eq!(raw, "dima")
        }
    }
}
