//! Repository tasks. Keep this crate independent of DSP so checks can run before it builds.
#![forbid(unsafe_code)]

use airwindows_build::Release;
use clap::{CommandFactory, Parser};
use std::env;
use std::fs;
use std::io::{self, Error};
use std::path::{Path, PathBuf};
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
    Test {
        /// Use trusted test libraries already built by this run under DIR/<format>/debug.
        #[arg(long, value_name = "DIR")]
        prebuilt: Option<PathBuf>,
        /// Skip a package's unit and integration tests when another job runs them.
        #[arg(long, value_name = "PACKAGE")]
        exclude: Vec<String>,
    },
    /// Prepare and validate a numbered source release from HEAD.
    Release {
        /// Stamp the current disposable checkout for native builds instead.
        #[arg(long, conflicts_with = "publish")]
        stamp: bool,
        /// Publish from a verified GitHub Actions push to main.
        #[arg(long)]
        publish: bool,
    },
    /// Build standalone plug-ins, audit their contents, and sign Mac bundles.
    #[command(after_help = "Example: cargo xtask package all rsPurestGain")]
    Package(Package),
    /// Compare existing local bundles with each effect’s Rust kernel.
    #[command(after_help = "Example: cargo xtask verify all rsPurestGain")]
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
        Task::Test { prebuilt, exclude } => test(prebuilt.as_deref(), &exclude),
        Task::Release { stamp, publish } => {
            let mode = if stamp {
                Release::Stamp
            } else if publish {
                Release::Publish
            } else {
                Release::Rehearse
            };
            mode.run("rsAirwindows")
        }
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

fn reference_tests() -> io::Result<()> {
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
    run(&mut Command::new("target/host_test"))
}

fn test(prebuilt: Option<&Path>, exclude: &[String]) -> io::Result<()> {
    if !cfg!(windows) {
        reference_tests()?;
    }
    let root = env::current_dir()?.join(prebuilt.unwrap_or(Path::new("target/native-tests")));
    for &format in xtask::NATIVE_FORMATS {
        if prebuilt.is_some() {
            if !root.join(format).join("debug").is_dir() {
                return Err(Error::other(format!(
                    "missing {format} test libraries in {}",
                    root.display()
                )));
            }
            continue;
        }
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
    let mut tests = Command::new(env!("CARGO"));
    tests.args([
        "test",
        "--locked",
        "--workspace",
        "--all-features",
        "--tests",
    ]);
    for package in exclude {
        tests.arg("--exclude").arg(package);
    }
    run(tests.env("RSAIRWINDOWS_TEST_LIBS", root))?;
    // Cargo cannot link cdylib-only plug-ins into doctests. Their unit
    // tests run in the workspace pass or independent kernel jobs.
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
    fn separate_test_jobs_can_exclude_package_patterns() {
        let Task::Test { prebuilt, exclude } = Task::try_parse_from([
            "xtask",
            "test",
            "--prebuilt",
            "native",
            "--exclude",
            "rs-*",
            "--exclude",
            "airwindows-host",
        ])
        .unwrap() else {
            panic!("expected test")
        };
        assert_eq!(prebuilt.as_deref(), Some(Path::new("native")));
        assert_eq!(exclude, ["rs-*", "airwindows-host"]);
    }

    #[test]
    fn invalid_arguments_cannot_start_a_package_build() {
        assert!(Task::try_parse_from(["xtask", "release", "--stamp", "--publish"]).is_err());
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
        for task in ["check", "test", "package", "verify", "release"] {
            let err = Task::try_parse_from(["xtask", task, "--help"]).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::DisplayHelp);
            if matches!(task, "package" | "verify") {
                assert!(
                    err.to_string()
                        .contains(&format!("cargo xtask {task} all rsPurestGain"))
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
