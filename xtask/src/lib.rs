//! Package options shared by the task runner and the Mac packager.
#![forbid(unsafe_code)]

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Select standalone Mac bundles by format, directory and effect.
#[derive(Debug, Parser)]
pub struct Package {
    /// Plug-in format.
    #[arg(value_enum, default_value = "both")]
    format: Format,

    /// Base directory for AU and VST3 bundles.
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
