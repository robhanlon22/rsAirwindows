//! Test rates and on-disk C++ reference profiles shared by the validation tools.
#![forbid(unsafe_code)]

#[doc(hidden)]
pub mod checks;
#[doc(hidden)]
pub mod fixtures;
#[doc(hidden)]
pub mod schedule;

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

/// Start one comparison with a full audio buffer. A one-frame call
/// can hide a startup ramp by reaching its target on the first sample.
pub const BUFFERED_START_RATE: u32 = 88_200;

/// Exercise each reconstruction period, including the three-frame
/// interval between 132.3 and 176.4 kHz. The native adapters and both
/// sample comparison tools use the same rates.
pub const RATES: [u32; 6] = [
    44_100,
    48_000,
    BUFFERED_START_RATE,
    96_000,
    132_300,
    192_000,
];

/// Select a reference set by precision and whether DSP fixes are applied.
#[derive(clap::Args, Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct Profile {
    /// Use upstream references without the fork's corrections.
    #[arg(long)]
    pub upstream: bool,
    /// Use single-precision VST references. The default covers double-precision VST and native AU.
    #[arg(long = "f32")]
    pub single: bool,
}

impl Profile {
    /// Readers hold a shared lock for the entire comparison. The generator
    /// holds the exclusive lock until it publishes the completed manifest.
    ///
    /// # Errors
    ///
    /// Returns the I/O error if the lock file cannot be opened or created.
    pub fn lock_file(self) -> io::Result<File> {
        let path = self.dir().join("render.lock");
        OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&path)
            .map_err(path_error(&path))
    }

    /// Directory dedicated to this combination of precision and corrections.
    pub fn dir(self) -> &'static Path {
        Path::new(match (self.single, self.upstream) {
            (false, false) => "target/reference",
            (false, true) => "target/reference-upstream",
            (true, false) => "target/reference32",
            (true, true) => "target/reference32-upstream",
        })
    }
}

/// Include the path and keep the original error kind in I/O diagnostics.
pub fn path_error(path: &Path) -> impl FnOnce(io::Error) -> io::Error + '_ {
    move |error| io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}
