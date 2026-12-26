use std::path::Path;
use std::process::Command;

fn agent() -> Command {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_agent"));
    cmd.current_dir(root);
    cmd
}

#[test]
fn rejects_commands_that_can_override_output_paths() {
    for args in [
        &["check", "--target-dir", "outside"][..],
        &["test", "--help"],
        &["run", "--data-dir=outside"],
        &["run", "--data-dir", "outside"],
        &["--tools", "run"],
        &["--tools", "review"],
        &["review", "--data-dir=outside"],
        &["unknown"],
    ] {
        let result = agent().args(args).output().unwrap();
        assert!(!result.status.success(), "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn review_shares_the_verify_session_and_reports_every_case() {
    let result = agent()
        .env("PATH", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/bin"))
        .arg("review")
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(17), "{result:?}");
    let out = String::from_utf8(result.stdout).unwrap();
    assert!(out.contains("src/main.rs"));
    let session = out
        .lines()
        .find(|line| line.starts_with('/') && line.contains("/.tmp/agent-"))
        .unwrap();
    assert!(!Path::new(session).exists());
    assert_eq!(out.lines().filter(|line| *line == session).count(), 4);
    for args in ["profile validate dima", "profile validate aa//", "unknown"] {
        assert!(
            out.contains(&format!("run --quiet --frozen -- {args}")),
            "{args}"
        );
    }
}

#[cfg(unix)]
#[test]
fn review_requires_an_error_exit_for_invalid_profiles() {
    for (code, expected) in [("1", 0), ("0", 1), ("101", 1)] {
        let result = agent()
            .env("PATH", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/bin"))
            .env("MOCK_INVALID_EXIT", code)
            .arg("review")
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(expected), "{result:?}");
    }
}

#[test]
fn missing_test_does_not_pass() {
    let result = agent()
        .args(["--tools", "test", "missing_test"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("test did not run"));
}

#[cfg(unix)]
#[test]
fn launcher_cleans_xcrun_cache_and_preserves_compiler_failure() {
    let result = Command::new("sh")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args([
            "-c",
            r#"rustc() { pwd -P; touch ./agent ./xcrun_db; return 23; }
               . ./agent"#,
            "./agent",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(23), "{result:?}");
    let boot = String::from_utf8(result.stdout).unwrap();
    let boot = Path::new(boot.trim_end());
    assert!(boot.is_absolute());
    assert!(!boot.exists());
}

#[cfg(unix)]
#[test]
fn verify_runs_every_step_and_keeps_first_failure() {
    let result = agent()
        .env("PATH", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/bin"))
        .arg("verify")
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(17), "{result:?}");
    let out = String::from_utf8(result.stdout).unwrap();
    let mut lines = out.lines();
    let session = Path::new(lines.next().unwrap());
    assert!(session.is_absolute());
    assert!(!session.exists());
    assert_eq!(lines.collect::<Vec<_>>(), ["fmt", "clippy", "test"]);
}

#[cfg(unix)]
#[test]
fn run_preserves_arguments_and_cleans_up_on_failure() {
    let result = agent()
        .env("PATH", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/bin"))
        .args(["run", "a b", "привет", "$HOME"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(23), "{result:?}");
    let out = String::from_utf8(result.stdout).unwrap();
    let mut lines = out.lines();
    let session = Path::new(lines.next().unwrap());
    assert!(session.is_absolute());
    assert!(!session.exists());
    assert_eq!(
        lines.collect::<Vec<_>>(),
        ["run", "--frozen", "--", "a b", "привет", "$HOME"]
    );
}
