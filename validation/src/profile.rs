//! Keep corrected and upstream renders separate for each processing precision.
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

#[derive(clap::Args, Debug, Copy, Clone, Default, PartialEq, Eq)]
pub(super) struct Profile {
    /// Use upstream references without the fork's corrections.
    #[arg(long)]
    pub(super) upstream: bool,
    /// Use single-precision VST references. The default covers double-precision VST and native AU.
    #[arg(long = "f32")]
    pub(super) single: bool,
}

impl Profile {
    /// Readers hold a shared lock for the entire comparison. The generator
    /// holds the exclusive lock until it publishes the completed manifest.
    pub(super) fn lock_file(self) -> io::Result<File> {
        let path = self.dir().join("render.lock");
        OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&path)
            .map_err(path_error(&path))
    }

    pub(super) fn dir(self) -> &'static Path {
        Path::new(match (self.single, self.upstream) {
            (false, false) => "target/reference",
            (false, true) => "target/reference-upstream",
            (true, false) => "target/reference32",
            (true, true) => "target/reference32-upstream",
        })
    }
}

pub(super) fn path_error(path: &Path) -> impl FnOnce(io::Error) -> io::Error + '_ {
    move |error| io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}
