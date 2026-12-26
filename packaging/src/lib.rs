//! Cargo invocations for suite native modules and their validation hosts.
#![forbid(unsafe_code)]

pub mod rack;

use airwindows_packaging::Target;
use std::{
    env, io,
    path::{Path, PathBuf},
    process::Command,
};

// Cargo supplies CARGO_HOME to the packager. Encode each argument separately so
// spaces in a checkout, a registry path or a caller's flags survive the build.
fn standalone_flags(root: &Path, home: &Path, encoded: &str, plain: &str) -> String {
    let mut flags: Vec<_> = if encoded.is_empty() {
        plain.split_ascii_whitespace().collect()
    } else {
        encoded.split('\x1f').collect()
    };
    let registry = format!("--remap-path-prefix={}=/cargo", home.display());
    let checkout = format!("--remap-path-prefix={}=/rsAirwindows", root.display());
    flags.extend([registry.as_str(), checkout.as_str()]);
    if cfg!(target_os = "macos") {
        // rustc's debuginfo stripping can discard the padding after an odd
        // indirect symbol count (rust-lang/rust#157750). Strip only the
        // staged file with Apple's tool, preserving the linker's alignment.
        flags.extend([
            "-Cstrip=none",
            "-Clink-arg=-Wl,-headerpad_max_install_names",
            "-Clink-arg=-Wl,-dead_strip",
        ]);
    } else {
        flags.push("-Cstrip=symbols");
    }
    flags.join("\x1f")
}

/// Compile with the selected ABI and a separate artifact directory so
/// a later invocation cannot replace a binary awaiting inspection.
///
/// # Errors
/// Propagates an unsupported ABI or missing Cargo environment.
pub fn cargo(
    root: &Path,
    work: &Path,
    target: Target,
    task: &str,
    profile: &str,
) -> io::Result<(Command, PathBuf)> {
    let triple = target.triple()?.unwrap_or(env!("NATIVE_TARGET"));
    let home = env::var_os("CARGO_HOME").ok_or_else(|| io::Error::other("missing CARGO_HOME"))?;
    let flags = standalone_flags(
        root,
        Path::new(&home),
        &env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default(),
        &env::var("RUSTFLAGS").unwrap_or_default(),
    );

    let mut command = Command::new(env!("CARGO"));
    command
        .current_dir(root)
        .env("CARGO_ENCODED_RUSTFLAGS", flags)
        .args([
            task,
            "--locked",
            "--profile",
            profile,
            "--target",
            triple,
            "--target-dir",
        ])
        .arg(work);
    Ok((command, work.join(triple).join(profile)))
}

/// Compile or run a multi-component adapter. Share dependencies between
/// its shipping executable and the independently invoked verification host.
///
/// # Errors
/// Propagates the errors from [cargo].
pub fn catalog(
    root: &Path,
    target: Target,
    format: &str,
    task: &str,
) -> io::Result<(Command, PathBuf)> {
    let (mut cmd, dir) = cargo(root, &root.join("target/catalog"), target, task, "release")?;
    if cfg!(target_os = "macos") {
        cmd.env("MACOSX_DEPLOYMENT_TARGET", "14.0");
    }
    cmd.args(["-p", &format!("airwindows-{format}")]);
    Ok((cmd, dir))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standalone_flags_preserve_argument_boundaries_and_cargo_precedence() {
        let flags = |encoded, plain| {
            standalone_flags(
                Path::new("/my repo"),
                Path::new("/my cargo"),
                encoded,
                plain,
            )
        };
        let defaults = [
            "--remap-path-prefix=/my cargo=/cargo",
            "--remap-path-prefix=/my repo=/rsAirwindows",
            #[cfg(target_os = "macos")]
            "-Cstrip=none",
            #[cfg(target_os = "macos")]
            "-Clink-arg=-Wl,-headerpad_max_install_names",
            #[cfg(target_os = "macos")]
            "-Clink-arg=-Wl,-dead_strip",
            #[cfg(not(target_os = "macos"))]
            "-Cstrip=symbols",
        ]
        .join("\x1f");
        assert_eq!(flags("", ""), defaults);
        assert_eq!(
            flags("", "  -C  opt-level=2  "),
            format!("-C\x1fopt-level=2\x1f{defaults}")
        );
        let encoded = "-L\x1f/path with spaces";
        assert_eq!(
            flags(encoded, "-C opt-level=0"),
            format!("{encoded}\x1f{defaults}")
        );
    }
}
