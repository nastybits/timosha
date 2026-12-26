use ::std::process::Command;
use std::process::Output;

#[test]
fn cli_rejects_invalid_profile() {
    let output = run_cli(&["profile", "validate", "aa//"]);

    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
    assert!(output.stdout.is_empty());
}

#[test]
fn cli_help_succeeds() {
    let output = run_cli(&["--help"]);

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(!output.stdout.is_empty());
}

#[test]
fn cli_accepts_valid_profile() {
    let output = run_cli(&["profile", "validate", "dima"]);

    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, b"dima\n");
}

fn run_cli(args: &[&str]) -> Output {
    let path = env!("CARGO_BIN_EXE_timosha");
    Command::new(path)
        .args(args)
        .output()
        .expect("Не удалось запустить Timosha")
}
