//! Run the independent per-effect checks against an existing, trusted package.
#![forbid(unsafe_code)]

use airwindows_catalog::select;
use clap::Parser;
use std::{io, process::Command};
use xtask::Package;

fn command(args: &Package) -> io::Result<Command> {
    let modules = select(&args.effects).map_err(io::Error::other)?;
    let mut command = Command::new(env!("CARGO"));
    command.args(["test", "--locked", "--release", "--lib", "--no-fail-fast"]);
    // Every selected crate supplies its own Rust reference implementation.
    // The verifier itself has no dependency on the processors.
    for (_, module) in modules {
        command
            .arg("--package")
            .arg(format!("rs-{}", module.replace('_', "-")));
    }
    command.args(["--", "--ignored", "--exact"]);
    for format in args.formats() {
        command.arg(format!("native_{format}_matches_kernel"));
    }
    command
        .env_remove("RSAIRWINDOWS_TEST_LIBS")
        .env("RSAIRWINDOWS_BUNDLES", std::path::absolute(&args.out)?);
    Ok(command)
}

fn main() -> io::Result<()> {
    let status = command(&Package::parse())?.status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "bundle verification failed ({status})"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_only_the_requested_kernels_and_adapters() -> io::Result<()> {
        let args = Package::parse_from(["verify", "au", "rsPurestGain", "Slew4"]);
        let command = command(&args)?;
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
                    "--exact",
                    "native_au_matches_kernel"
                ]
                .map(std::ffi::OsStr::new)
            )
        );
        Ok(())
    }

    #[test]
    fn rejects_unknown_or_repeated_effects() {
        for names in [&["rsBadName"][..], &["Slew4", "rsSlew4"]] {
            let args =
                Package::parse_from(["verify", "both"].into_iter().chain(names.iter().copied()));
            assert!(command(&args).is_err());
        }
    }
}
