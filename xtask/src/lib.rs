//! Package options shared by the task runner and the Mac packager.
#![forbid(unsafe_code)]

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Build, sign and verify standalone Mac plug-ins.
#[derive(Debug, Parser)]
#[command(after_help = "Example: cargo xtask package both rsPurestGain")]
pub struct Package {
    /// Plug-in format to build.
    #[arg(value_enum, default_value = "both")]
    format: Format,

    /// Output directory for bundles and ZIP archives.
    #[arg(long, value_name = "DIR", default_value = "dist")]
    pub out: PathBuf,

    /// Case-sensitive names with or without the rs prefix. Omit to build all effects.
    #[arg(value_name = "EFFECT")]
    pub effects: Vec<String>,
}

impl Package {
    /// Directories for the selected bundle formats, in build order.
    #[must_use]
    pub fn formats(&self) -> &'static [&'static str] {
        match self.format {
            Format::Both => &["au", "vst3"],
            Format::Au => &["au"],
            Format::Vst3 => &["vst3"],
        }
    }
}

/// Mac bundle formats supported by the packager.
#[derive(Clone, Copy, Debug, ValueEnum)]
enum Format {
    /// Audio Units and VST3.
    Both,
    /// Audio Units only.
    Au,
    /// VST3 only.
    Vst3,
}
