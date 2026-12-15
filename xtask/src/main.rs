//! Repository tasks. Keep this crate independent of DSP so checks can run before it builds.
#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::io::{self, Error};
use std::path::Path;
use std::process::{Command, ExitCode};

const HELP: &str = "\
Usage: cargo xtask <task>

  check [--format]   Check formatting (or apply it), then run Clippy
  test               Run the sync, reference host, workspace and exporter tests
  package [both|au|vst3] [--out DIR] [EFFECT ...]
                     Check and package Mac plug-ins (default: both formats, all effects)

Example: cargo xtask package both rsPurestGain";

fn main() -> ExitCode {
    match dispatch() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch() -> io::Result<()> {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))?;
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["-h" | "--help" | "help"] | ["package" | "check" | "test", "-h" | "--help"] => {
            println!("{HELP}");
            Ok(())
        }
        ["check"] => check(false),
        ["check", "--format"] => check(true),
        ["test"] => test(),
        ["package", args @ ..] => package(args),
        _ => Err(Error::other(HELP)),
    }
}

fn run(command: &mut Command) -> io::Result<()> {
    let status = command
        .status()
        .map_err(|e| Error::new(e.kind(), format!("{command:?}: {e}")))?;
    if !status.success() {
        return Err(Error::other(format!("{command:?} failed ({status})")));
    }
    Ok(())
}

fn cargo(args: &[&str]) -> io::Result<()> {
    run(Command::new(env!("CARGO")).args(args))
}

fn check(format: bool) -> io::Result<()> {
    if format {
        cargo(&["fmt", "--all"])?;
    } else {
        cargo(&["fmt", "--all", "--check"])?;
    }
    cargo(&[
        "clippy",
        "--locked",
        "--workspace",
        "--all-features",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])
}

fn test() -> io::Result<()> {
    run(Command::new("python3").args([
        "-B",
        "-m",
        "unittest",
        "discover",
        "-s",
        ".agents/skills/airwindows-sync/scripts",
    ]))?;
    fs::create_dir_all("target")?;
    run(Command::new("clang++").args([
        "-std=c++20",
        "validation/host_test.cpp",
        "-o",
        "target/host_test",
    ]))?;
    run(&mut Command::new("target/host_test"))?;
    cargo(&["test", "--locked", "--workspace", "--all-features"])?;
    cargo(&[
        "test",
        "--locked",
        "-p",
        "airwindows-dsp",
        "--example",
        "export_catalog",
    ])
}

fn package(args: &[&str]) -> io::Result<()> {
    if !cfg!(target_os = "macos") {
        return Err(Error::other("packaging requires macOS"));
    }
    check(false)?;
    run(Command::new(env!("CARGO"))
        .args(["run", "--locked", "-p", "airwindows-package", "--"])
        .args(args))
}
