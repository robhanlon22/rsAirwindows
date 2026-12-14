//! Keep corrected and upstream renders separate for each processing precision.
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub(super) struct Profile {
    pub(super) upstream: bool,
    pub(super) single: bool,
}

impl Profile {
    pub(super) fn parse(args: impl IntoIterator<Item = OsString>) -> (Self, Vec<OsString>) {
        let mut profile = Self::default();
        let mut positional = Vec::new();
        for arg in args {
            if arg == "--upstream" {
                profile.upstream = true;
            } else if arg == "--f32" {
                profile.single = true;
            } else {
                positional.push(arg);
            }
        }
        (profile, positional)
    }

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

#[cfg(test)]
mod tests {
    use super::Profile;
    use std::ffi::OsString;
    use std::path::Path;

    #[test]
    fn flags_preserve_positional_order_and_select_distinct_profiles() {
        for (flags, dir) in [
            (vec![], "target/reference"),
            (vec!["--upstream"], "target/reference-upstream"),
            (vec!["--f32"], "target/reference32"),
            (vec!["--upstream", "--f32"], "target/reference32-upstream"),
        ] {
            let args = ["A"]
                .into_iter()
                .chain(flags)
                .chain(["B"])
                .map(OsString::from);
            let (profile, names) = Profile::parse(args);
            assert_eq!(profile.dir(), Path::new(dir));
            assert_eq!(names, ["A", "B"]);
        }
    }
}
