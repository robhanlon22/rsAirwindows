//! Bundle layout, release archives and macOS packaging for the Airwindows ports.
//! The caller owns product identities, versions, input binaries and staging.
#![forbid(unsafe_code)]

pub mod archive;
#[cfg(feature = "desktop")]
pub mod desktop;
#[cfg(target_os = "linux")]
pub mod lv2;
pub mod rack;
mod target;
pub use target::Target;
#[cfg(target_os = "macos")]
pub mod macos;

use std::{
    fs,
    io::{self, Error, ErrorKind},
    path::Path,
    process::Command,
};

// Product names and direct archive members are always single path components,
// even when the host uses different directory separators from the recipient.
fn component(value: &str) -> io::Result<()> {
    if matches!(value, "" | "." | "..") || value.contains(['/', '\\', ':', '\0']) {
        Err(Error::new(
            ErrorKind::InvalidInput,
            format!("invalid file name {value:?}"),
        ))
    } else {
        Ok(())
    }
}

fn reject_link(path: &Path) -> io::Result<()> {
    if path.is_symlink() {
        return Err(Error::other(format!(
            "refusing symlink at {}",
            path.display()
        )));
    }
    Ok(())
}

/// Copy a file to a staging directory, creating its parents.
///
/// # Errors
/// Fails on a symlink destination, a non-file input or a failed copy.
pub fn copy(source: &Path, dest: impl AsRef<Path>) -> io::Result<()> {
    let dest = dest.as_ref();
    if !source.is_file() {
        return Err(Error::other(format!(
            "expected a file at {}",
            source.display()
        )));
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    reject_link(dest)?;
    fs::copy(source, dest).map_err(|e| {
        Error::new(
            e.kind(),
            format!("copy {} to {}: {e}", source.display(), dest.display()),
        )
    })?;
    Ok(())
}

const NOTICES: [&str; 3] = ["LICENSE", "THIRD_PARTY.md", "DEPENDENCIES.txt"];

/// Copy the desktop product's license and notices to its staging directory.
///
/// # Errors
/// Returns the first failed copy, including a missing notice.
pub fn notices(root: &Path, dest: &Path) -> io::Result<()> {
    for file in NOTICES {
        copy(&root.join(file), dest.join(file))?;
    }
    Ok(())
}

// Keep the product and its verification host on the same Cargo features.
// An empty slice leaves Cargo's defaults and the existing command intact.
fn cargo_features(command: &mut Command, features: &[&str]) {
    for feature in features {
        command.arg(format!("--features={feature}"));
    }
}

fn run(command: &mut Command) -> io::Result<()> {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::other(format!("{command:?} failed ({status})")))
    }
}
