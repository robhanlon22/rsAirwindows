//! Package options shared by the task runner and the native packager.
#![forbid(unsafe_code)]

use airwindows_packaging::Target;
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Select standalone plug-ins by format, directory and effect.
#[derive(Debug, Parser)]
pub struct Package {
    /// Plug-in format.
    #[arg(value_enum, default_value = "all")]
    format: Format,

    /// Build or load 32-bit x86 plug-ins on Linux or Windows.
    #[arg(long)]
    pub i686: bool,

    /// Base directory for packaged plug-ins (dist/i686 for --i686).
    #[arg(
        long,
        value_name = "DIR",
        default_value = "dist",
        default_value_if("i686", "true", "dist/i686")
    )]
    pub out: PathBuf,

    /// Case-sensitive names with or without the rs prefix. Omit to select all effects.
    #[arg(value_name = "EFFECT")]
    pub effects: Vec<String>,
}

impl Package {
    /// Architecture of the plug-ins and of the process that loads them.
    #[must_use]
    pub const fn target(&self) -> Target {
        if self.i686 {
            Target::I686
        } else {
            Target::Native
        }
    }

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
