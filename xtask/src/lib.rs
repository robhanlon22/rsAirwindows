//! Package options shared by the task runner and the native packager.
#![forbid(unsafe_code)]

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Select standalone plug-ins by format, directory and effect.
#[derive(Debug, Parser)]
pub struct Package {
    /// Plug-in format.
    #[arg(value_enum, default_value = "all")]
    format: Format,

    /// Base directory for packaged plug-ins.
    #[arg(long, value_name = "DIR", default_value = "dist")]
    pub out: PathBuf,

    /// Case-sensitive names with or without the rs prefix. Omit to select all effects.
    #[arg(value_name = "EFFECT")]
    pub effects: Vec<String>,
}

impl Package {
    /// Directories for the selected bundle formats, in build order.
    #[must_use]
    pub fn formats(&self) -> &'static [&'static str] {
        match self.format {
            Format::All => NATIVE_FORMATS,
            #[cfg(target_os = "macos")]
            Format::Both => &["au", "vst3"],
            #[cfg(target_os = "macos")]
            Format::Au => &["au"],
            Format::Clap => &["clap"],
            Format::Vst3 => &["vst3"],
        }
    }
}

/// Standalone formats supported on this host.
pub const NATIVE_FORMATS: &[&str] = &[
    #[cfg(target_os = "macos")]
    "au",
    "vst3",
    "clap",
];

/// Native plug-in formats supported by the packager.
#[derive(Clone, Copy, Debug, ValueEnum)]
enum Format {
    /// All formats supported on this platform.
    All,
    /// Audio Units and VST3 (legacy Mac selection).
    #[cfg(target_os = "macos")]
    Both,
    /// Audio Units only.
    #[cfg(target_os = "macos")]
    Au,
    /// CLAP only.
    Clap,
    /// VST3 only.
    Vst3,
}
