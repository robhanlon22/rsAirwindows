//! Package options shared by the task runner and the native packager.
#![forbid(unsafe_code)]

use airwindows_packaging::Target;
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Select individual plug-ins or a complete catalog bundle.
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

    /// Case-sensitive names with or without the rs prefix. Omit for catalog bundles.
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

    /// Validate format-specific restrictions before building or launching a host.
    ///
    /// # Errors
    /// Rejects unavailable architectures and selections within a shared bundle.
    pub fn validate(&self) -> std::io::Result<()> {
        self.target().triple()?;
        if matches!(self.format, Format::Rack) && self.i686 {
            return Err(std::io::Error::other("Rack 2 requires a 64-bit host"));
        }
        if !self.effects.is_empty() && !self.formats().iter().all(|f| NATIVE_FORMATS.contains(f)) {
            return Err(std::io::Error::other(
                "this format always contains the whole catalog",
            ));
        }
        Ok(())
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
            #[cfg(target_os = "macos")]
            Format::Auv3 => &["auv3"],
            Format::Rack => &["rack"],
            #[cfg(target_os = "linux")]
            Format::Lv2 => &["lv2"],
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
    /// All per-effect formats supported on this platform.
    All,
    /// AUv2 and VST3 components.
    #[cfg(target_os = "macos")]
    Both,
    /// The full catalog as an AUv3 extension in one app.
    #[cfg(target_os = "macos")]
    Auv3,
    /// AUv2 components only.
    #[cfg(target_os = "macos")]
    Au,
    /// VCV Rack 2 catalog (Mac arm64 or Linux x64, requires RACK_DIR).
    Rack,
    /// The full catalog as one Linux LV2 bundle.
    #[cfg(target_os = "linux")]
    Lv2,
    /// CLAP only.
    Clap,
    /// VST3 only.
    Vst3,
}
