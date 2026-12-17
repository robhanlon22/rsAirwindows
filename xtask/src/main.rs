//! Repository tasks. Keep this crate independent of DSP so checks can run before it builds.
#![forbid(unsafe_code)]

use clap::{CommandFactory, Parser};
use std::env;
use std::fs;
use std::io::{self, Error};
use std::path::Path;
use std::process::{Command, ExitCode};
use xtask::Package;

/// Check, test and package rsAirwindows.
#[derive(Debug, Parser)]
#[command(bin_name = "cargo xtask")]
enum Task {
    /// Check Rust formatting and run Clippy on all targets.
    Check {
        /// Apply formatting before running Clippy.
        #[arg(long)]
        format: bool,
    },
    /// Run the sync, reference host, workspace and catalog exporter tests.
    Test,
    /// Build and sign standalone Mac plug-ins and check their contents.
    #[command(after_help = "Example: cargo xtask package both rsPurestGain")]
    Package(Package),
    /// Compare existing local bundles with each effect’s Rust kernel.
    #[command(after_help = "Example: cargo xtask verify both rsPurestGain")]
    Verify(Package),
}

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
    if env::args_os().len() == 1 {
        return Task::command().print_help();
    }
    match Task::parse() {
        Task::Check { format } => check(format),
        Task::Test => test(),
        Task::Package(_) => package("airwindows-package"),
        Task::Verify(_) => package("verify"),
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
    let root = env::current_dir()?.join("target/native-tests");
    for format in ["au", "vst3"] {
        run(Command::new(env!("CARGO"))
            .args([
                "build",
                "--locked",
                "--lib",
                "--no-default-features",
                "--features",
                format,
                "--package",
                "rs-*",
                "--target-dir",
            ])
            .arg(root.join(format)))?;
    }
    run(Command::new(env!("CARGO"))
        .args([
            "test",
            "--locked",
            "--workspace",
            "--all-features",
            "--tests",
        ])
        .env("RSAIRWINDOWS_TEST_LIBS", root))?;
    // Cargo cannot link cdylib-only plug-ins into doctests. Their unit
    // tests run in the workspace pass above.
    cargo(&[
        "test",
        "--locked",
        "--workspace",
        "--all-features",
        "--exclude",
        "rs-*",
        "--doc",
    ])
}

fn package(binary: &str) -> io::Result<()> {
    if !cfg!(target_os = "macos") {
        return Err(Error::other("packaging requires macOS"));
    }
    run(Command::new(env!("CARGO"))
        .args([
            "run",
            "--locked",
            "-p",
            "airwindows-package",
            "--bin",
            binary,
            "--",
        ])
        // Forward the original package arguments, including non-UTF-8 paths.
        .args(env::args_os().skip(2)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    #[test]
    fn runner_preserves_effect_names_and_custom_output_directory() {
        let command = Task::try_parse_from([
            "xtask",
            "package",
            "vst3",
            "Slew4",
            "--out",
            "my builds",
            "rsMadoggy",
        ])
        .unwrap();
        let Task::Package(args) = command else {
            panic!("expected package")
        };
        assert_eq!(args.formats(), ["vst3"]);
        assert_eq!(args.out, Path::new("my builds"));
        assert_eq!(args.effects, ["Slew4", "rsMadoggy"]);
    }

    #[test]
    fn invalid_arguments_cannot_start_a_package_build() {
        for args in [
            &["both", "--out"][..],
            &["au", "--out", "--help"],
            &["au", "--out", ""],
            &["au", "--out", "one", "--out", "two"],
            &["vst2"],
            &["both", "--format"],
        ] {
            let command = ["xtask", "package"].into_iter().chain(args.iter().copied());
            assert!(Task::try_parse_from(command).is_err(), "{args:?}");
        }
    }

    #[test]
    fn each_task_has_help_and_only_check_accepts_format() {
        for task in ["check", "test", "package", "verify"] {
            let err = Task::try_parse_from(["xtask", task, "--help"]).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::DisplayHelp);
            if matches!(task, "package" | "verify") {
                assert!(
                    err.to_string()
                        .contains(&format!("cargo xtask {task} both rsPurestGain"))
                );
            }
        }
        assert!(matches!(
            Task::try_parse_from(["xtask", "check", "--format"]),
            Ok(Task::Check { format: true })
        ));
        assert!(Task::try_parse_from(["xtask", "test", "--format"]).is_err());
    }
}
