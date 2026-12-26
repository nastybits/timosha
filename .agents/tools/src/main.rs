mod session;

use session::Session;
use std::env;
use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::{Command, ExitCode, ExitStatus, Stdio};

const USAGE: &str = "Usage: ./agent [--tools] <command>
  test [NAME]    Run all tests or one exact test name (including module path)
  run [ARGS...]  Run Timosha with an isolated data directory
  check          Check the workspace
  verify         Check formatting, lint all targets and run tests
  review         Show R01 context, verify and exercise the Timosha CLI
  doctor         Print local Rust tool versions and installed targets
  --tools        Select the agent package for test, check or verify";

fn exit_code(status: ExitStatus) -> u8 {
    status
        .code()
        .and_then(|code| code.try_into().ok())
        .unwrap_or(1)
}

fn run(cmd: &mut Command) -> io::Result<u8> {
    cmd.status()
        .map(exit_code)
        .map_err(|e| io::Error::other(format!("{}: {e}", cmd.get_program().to_string_lossy())))
}

// Cargo exits successfully even when the filter selects no tests.
fn exact_test(cmd: &mut Command, name: &str) -> io::Result<u8> {
    let mut child = cmd
        .args(["--", "--exact", "--format=pretty", name])
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("missing stdout"))?;
    let mut passed = false;
    let output = (|| -> io::Result<()> {
        let mut out = io::stdout().lock();
        for line in io::BufReader::new(stdout).split(b'\n') {
            let line = line?;
            passed |= line.starts_with(b"test result: ok. 1 passed;");
            out.write_all(&line)?;
            out.write_all(b"\n")?;
        }
        Ok(())
    })();
    let code = exit_code(child.wait()?);
    output?;
    if code == 0 && !passed {
        return Err(io::Error::other(format!("test did not run: {name}")));
    }
    Ok(code)
}

fn sequence(session: &Session, cwd: &Path, steps: &[(&str, &[&str])]) -> io::Result<u8> {
    let mut first_failure = 0;
    for &(program, args) in steps {
        eprintln!("> {program} {}", args.join(" "));
        let code = run(session.command(cwd, program)?.args(args))?;
        if first_failure == 0 {
            first_failure = code;
        }
    }
    Ok(first_failure)
}

fn verify(session: &Session, cwd: &Path) -> io::Result<u8> {
    sequence(
        session,
        cwd,
        &[
            ("cargo", &["fmt", "--all", "--", "--check"]),
            (
                "cargo",
                &[
                    "clippy",
                    "--workspace",
                    "--all-targets",
                    "--frozen",
                    "--",
                    "-D",
                    "warnings",
                ],
            ),
            ("cargo", &["test", "--workspace", "--frozen"]),
        ],
    )
}

fn review(session: &Session, root: &Path) -> io::Result<u8> {
    let plan = root.join(".plan/ai-assistant-development-plan.md");
    match std::fs::read_to_string(plan) {
        Ok(text) => {
            if let Some(row) = text.lines().find(|line| line.starts_with("| R01 |")) {
                println!("{row}");
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => eprintln!("No local plan"),
        Err(e) => return Err(e),
    }
    println!(
        "--- src/main.rs ---\n{}",
        std::fs::read_to_string(root.join("src/main.rs"))?
    );
    let mut failure = verify(session, root)?;
    for (args, expected) in [
        (&["profile", "validate", "dima"][..], Some("dima")),
        (&["profile", "validate", "aa//"][..], None),
        (&["unknown"][..], None),
    ] {
        println!("> timosha {}", args.join(" "));
        let output = session
            .command(root, "cargo")?
            .args(["run", "--quiet", "--frozen", "--"])
            .args(args)
            .output()?;
        io::stdout().write_all(&output.stdout)?;
        io::stderr().write_all(&output.stderr)?;
        let ok = match expected {
            Some(value) => {
                output.status.success()
                    && String::from_utf8_lossy(&output.stdout).trim_end_matches(['\r', '\n'])
                        == value
            }
            None => {
                // Cargo build failures and Rust panics usually return 101.
                !matches!(output.status.code(), None | Some(0 | 101))
                    && output.stdout.is_empty()
                    && !output.stderr.is_empty()
            }
        };
        println!("{} ({})", if ok { "PASS" } else { "FAIL" }, output.status);
        if !ok && failure == 0 {
            failure = 1;
        }
    }
    Ok(failure)
}

fn execute(session: &Session, root: &Path, args: &[OsString]) -> io::Result<u8> {
    let tools = args.first().is_some_and(|s| s == "--tools");
    let cwd = if tools {
        root.join(".agents/tools")
    } else {
        root.to_owned()
    };
    let args = &args[usize::from(tools)..];
    let command = args.first().and_then(|s| s.to_str());
    let rest = args.get(1..).unwrap_or_default();
    let cargo = || session.command(&cwd, "cargo");
    match (command, rest) {
        (Some("review"), []) if !tools => review(session, root),
        (Some("check"), []) => run(cargo()?.args(["check", "--workspace", "--frozen"])),
        (Some("test"), []) => run(cargo()?.args(["test", "--workspace", "--frozen"])),
        (Some("test"), [name]) => {
            let name = name
                .to_str()
                .filter(|n| !n.is_empty() && !n.starts_with('-'))
                .ok_or_else(|| io::Error::other("expected an exact test name"))?;
            exact_test(cargo()?.args(["test", "--workspace", "--frozen"]), name)
        }
        (Some("run"), args) if !tools => {
            if args
                .iter()
                .any(|arg| arg.to_string_lossy().starts_with("--data-dir"))
            {
                return Err(io::Error::other(
                    "--data-dir would override the isolated profile",
                ));
            }
            run(cargo()?.args(["run", "--frozen", "--"]).args(args))
        }
        (Some("verify"), []) => verify(session, &cwd),
        (Some("doctor"), []) if !tools => sequence(
            session,
            &cwd,
            &[
                ("rustup", &["--version"]),
                ("rustc", &["--version"]),
                ("cargo", &["--version"]),
                ("rustfmt", &["--version"]),
                ("cargo", &["clippy", "--version"]),
                ("rustup", &["target", "list", "--installed"]),
            ],
        ),
        _ => {
            eprintln!("{USAGE}");
            Ok(2)
        }
    }
}

fn start() -> io::Result<u8> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.is_empty() || args == ["--help"] || args == ["-h"] {
        println!("{USAGE}");
        return Ok(0);
    }
    let root = env::current_dir()?.canonicalize()?;
    if !root.join("Cargo.toml").is_file() || !root.join(".agents/tools/Cargo.toml").is_file() {
        return Err(io::Error::other("run from the Timosha repository root"));
    }
    let session = Session::create(&root)?;
    let result = execute(&session, &root, &args);
    session.cleanup()?;
    result
}

fn main() -> ExitCode {
    match start() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("agent: {e}");
            ExitCode::FAILURE
        }
    }
}
