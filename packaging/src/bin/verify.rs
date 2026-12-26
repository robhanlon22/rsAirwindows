//! Run independent checks against existing, trusted bundles.
#![forbid(unsafe_code)]

use airwindows_catalog::select;
use clap::Parser;
use std::collections::BTreeSet;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use xtask::Package;

struct Verification {
    command: Command,
    expected: BTreeSet<String>,
}

impl Verification {
    fn new(args: &Package) -> io::Result<Self> {
        let effects = select(&args.effects).map_err(io::Error::other)?;
        let mut command = Command::new(env!("CARGO"));
        command.args(["test", "--locked", "--release", "--lib", "--no-fail-fast"]);
        if let Some(triple) = args.target().triple()? {
            command.args(["--target", triple]);
        }
        let mut expected = BTreeSet::new();
        for effect in effects {
            let package = effect.package_name();
            command.arg("--package").arg(&package);
            for format in args.formats() {
                expected.insert(format!(
                    "{package} {format} {}",
                    effect.metadata.plugin_name()
                ));
            }
        }
        // Successful tests print their own identity after the last comparison.
        // Use captured output so parallel tests cannot interleave these lines.
        command.args(["--", "--ignored", "--show-output", "--exact"]);
        for format in args.formats() {
            command.arg(format!("native_{format}_matches_kernel"));
        }
        command
            .env(
                "RSAIRWINDOWS_HOST_BITS",
                if args.target().is_i686() { "32" } else { "64" },
            )
            .env_remove("RUST_TEST_NOCAPTURE")
            .env_remove("RSAIRWINDOWS_TEST_LIBS")
            .env("RSAIRWINDOWS_BUNDLES", std::path::absolute(&args.out)?);
        Ok(Self { command, expected })
    }

    // A filter matching no tests still exits successfully.
    // Only inspect our own messages, never Cargo's summaries or progress text.
    fn confirm(mut self, output: &str) -> io::Result<usize> {
        let total = self.expected.len();
        for check in output
            .lines()
            .filter_map(|line| line.strip_prefix("Verified bundle "))
        {
            if !self.expected.remove(check) {
                return Err(io::Error::other(format!(
                    "unexpected or repeated verification of {check}"
                )));
            }
        }
        if let Some(first) = self.expected.first() {
            return Err(io::Error::other(format!(
                "{} of {total} bundle checks missing, starting with {first}",
                self.expected.len()
            )));
        }
        Ok(total)
    }

    fn run(mut self) -> io::Result<()> {
        let output = self.command.stderr(Stdio::inherit()).output()?;
        if !output.status.success() {
            io::stderr().write_all(&output.stdout)?;
            return Err(io::Error::other(format!(
                "bundle verification failed ({})",
                output.status
            )));
        }
        let count = self.confirm(&String::from_utf8_lossy(&output.stdout))?;
        if count == 1 {
            println!("Verified one native bundle against its Rust kernel.");
        } else {
            println!("Verified {count} native bundles against their Rust kernels.");
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn verify_lv2(args: &Package) -> io::Result<()> {
    use airwindows_packaging::lv2::{info, uris};

    let root = std::env::current_dir()?;
    let bundle = std::path::absolute(&args.out)?.join("lv2/rsAirwindows.lv2");
    args.target()
        .verify_binary(&bundle.join("rsAirwindows.so"))?;
    let uri = |name: &str| format!("https://github.com/robhanlon22/rsAirwindows#{name}");
    let mut expected: Vec<_> = airwindows_catalog::entries()
        .map(|entry| uri(entry.metadata.name))
        .collect();
    let mut discovered = uris(&bundle)?;
    expected.sort_unstable();
    discovered.sort_unstable();
    if discovered != expected {
        return Err(io::Error::other("LV2 discovery does not match the catalog"));
    }
    let console = info(&bundle, &uri("ConsoleX2Pre"))?;
    for name in ["rsConsoleX2Pre", "X11UI", "Enabled", "Latency"] {
        if !console.contains(name) {
            return Err(io::Error::other(format!("LV2 metadata missing {name}")));
        }
    }
    let (mut host, _) = airwindows_package::catalog(&root, args.target(), "lv2", "run")?;
    let status = host
        .args(["--example", "lv2_host", "--"])
        .arg(bundle)
        .arg("--gui")
        .status()?;
    if !status.success() {
        return Err(io::Error::other("LV2 host verification failed"));
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args = Package::parse();
    args.validate()?;
    #[cfg(target_os = "linux")]
    if args.formats() == ["lv2"] {
        return verify_lv2(&args);
    }
    if args.formats() == ["rack"] {
        return airwindows_package::rack::run(&std::env::current_dir()?, &args.out, true);
    }
    #[cfg(target_os = "macos")]
    if args.formats() == ["auv3"] {
        let root = std::env::current_dir()?;
        let (mut host, _) = airwindows_package::catalog(&root, args.target(), "auv3", "run")?;
        let app = std::path::absolute(&args.out)?.join("auv3/rsAirwindows.app");
        let status = host
            .args(["--example", "auv3_host", "--", "--bundle"])
            .arg(app)
            .arg("--gui")
            .status()?;
        return if status.success() {
            Ok(())
        } else {
            Err(io::Error::other("AUv3 verification failed"))
        };
    }
    Verification::new(&args)?.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i686_uses_a_32_bit_test_host() -> io::Result<()> {
        let args = Package::parse_from(["verify", "vst3", "PurestGain", "--i686"]);
        let Ok(Some(triple)) = args.target().triple() else {
            assert!(Verification::new(&args).is_err());
            return Ok(());
        };
        let command = Verification::new(&args)?.command;
        let parts: Vec<_> = command.get_args().collect();
        assert!(
            parts
                .windows(2)
                .any(|p| p[0] == "--target" && p[1] == triple)
        );
        assert!(
            command.get_envs().any(
                |(k, v)| k == "RSAIRWINDOWS_HOST_BITS" && v == Some(std::ffi::OsStr::new("32"))
            )
        );
        Ok(())
    }

    #[test]
    fn selects_only_the_requested_kernels_and_adapters() -> io::Result<()> {
        let args = Package::parse_from(["verify", "clap", "rsPurestGain", "Slew4"]);
        let command = Verification::new(&args)?.command;
        let args: Vec<_> = command.get_args().collect();
        assert!(
            args.ends_with(
                &[
                    "--package",
                    "rs-purest-gain",
                    "--package",
                    "rs-slew4",
                    "--",
                    "--ignored",
                    "--show-output",
                    "--exact",
                    "native_clap_matches_kernel"
                ]
                .map(std::ffi::OsStr::new)
            )
        );
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn every_selected_format_must_report_once_for_the_right_effect() -> io::Result<()> {
        let args = Package::parse_from(["verify", "both", "rsPurestGain"]);
        let au = "Verified bundle rs-purest-gain au rsPurestGain\n";
        let vst = "Verified bundle rs-purest-gain vst3 rsPurestGain\n";
        let check = |output: &str| Verification::new(&args)?.confirm(output);
        assert_eq!(check(&format!("{vst}unrelated output\n{au}"))?, 2);
        for output in [
            "running 0 tests\ntest result: ok. 0 passed".to_owned(),
            au.to_owned(),
            format!("{vst}{vst}"),
            format!("{au}{vst}{au}"),
            format!("{au}Verified bundle rs-purest-gain vst3 rsSlew4"),
            format!("{au}Verified bundle rs-slew4 vst3 rsPurestGain"),
        ] {
            assert!(check(&output).is_err(), "{output}");
        }
        let only = Package::parse_from(["verify", "au", "PurestGain"]);
        assert_eq!(Verification::new(&only)?.confirm(au)?, 1);
        assert!(Verification::new(&only)?.confirm(vst).is_err());
        Ok(())
    }

    #[test]
    fn rejects_unknown_or_repeated_effects() {
        for names in [&["rsBadName"][..], &["Slew4", "rsSlew4"]] {
            let args =
                Package::parse_from(["verify", "all"].into_iter().chain(names.iter().copied()));
            assert!(Verification::new(&args).is_err());
        }
    }
}
