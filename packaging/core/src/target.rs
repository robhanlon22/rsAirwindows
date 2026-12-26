//! The build tool runs on the host. Module layout follows the destination ABI.
use crate::component;
use object::{Architecture, BinaryFormat, Object, ObjectKind};
use std::{
    env::consts::{ARCH, OS},
    fs,
    io::{self, Error},
    path::{Path, PathBuf},
};

/// Plug-in ABI selected for the host operating system.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Target {
    /// Use the architecture of the running build tool.
    #[default]
    Native,
    /// Build plug-ins for 32-bit x86 hosts on Linux or Windows.
    I686,
}

impl Target {
    /// Explicit Cargo target for cross builds, or `None` for a native build.
    ///
    /// # Errors
    /// A 32-bit x86 plug-in needs a Linux or Windows host.
    pub fn triple(self) -> io::Result<Option<&'static str>> {
        match (self, OS) {
            (Self::Native, _) => Ok(None),
            (Self::I686, "linux") => Ok(Some("i686-unknown-linux-gnu")),
            (Self::I686, "windows") => Ok(Some("i686-pc-windows-msvc")),
            (Self::I686, _) => Err(Error::other("i686 plug-ins require Linux or Windows")),
        }
    }

    /// Whether this build produces 32-bit x86 plug-ins, including in a native x86 host.
    #[must_use]
    pub const fn is_i686(self) -> bool {
        matches!(self, Self::I686) || cfg!(target_arch = "x86")
    }

    /// Name of the destination architecture in distribution file names.
    #[must_use]
    pub const fn arch(self) -> &'static str {
        if self.is_i686() {
            "i686"
        } else if cfg!(all(target_arch = "aarch64", not(target_os = "linux"))) {
            "arm64"
        } else {
            ARCH
        }
    }

    /// Binary path relative to the directory containing the VST3 bundle.
    ///
    /// # Errors
    /// Rejects invalid names and unsupported desktop architectures.
    pub fn vst3_path(self, name: &str) -> io::Result<PathBuf> {
        component(name)?;
        self.triple()?;
        let contents = PathBuf::from(format!("{name}.vst3/Contents"));
        let arch = self.arch();
        let path = match (OS, arch) {
            ("macos", _) => contents.join("MacOS").join(name),
            ("windows", "i686") => contents.join(format!("x86-win/{name}.vst3")),
            ("windows", "arm64" | "arm64ec" | "x86_64") => {
                contents.join(format!("{arch}-win/{name}.vst3"))
            }
            ("linux", "i686" | "aarch64" | "x86_64") => {
                contents.join(format!("{arch}-linux/{name}.so"))
            }
            _ => return Err(Error::other(format!("unsupported VST3 target {arch}-{OS}"))),
        };
        Ok(path)
    }

    /// Check a native executable or shared module without loading it.
    ///
    /// # Errors
    /// Rejects unreadable files and binaries with the wrong format, CPU or bitness.
    pub fn verify_binary(self, path: &Path) -> io::Result<()> {
        let data = fs::read(path)?;
        self.verify_image(&data)
            .map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))
    }

    /// Check a staged image in memory against the chosen plug-in ABI.
    ///
    /// # Errors
    /// Rejects unrecognized, non-executable and wrong-architecture images.
    pub fn verify_image(self, data: &[u8]) -> io::Result<()> {
        self.triple()?;
        let format = match OS {
            "macos" => BinaryFormat::MachO,
            "windows" => BinaryFormat::Pe,
            "linux" => BinaryFormat::Elf,
            _ => return Err(Error::other("unsupported binary format")),
        };
        let architecture = match self.arch() {
            "i686" => Architecture::I386,
            "x86_64" => Architecture::X86_64,
            "arm64" | "aarch64" | "arm64ec" => Architecture::Aarch64,
            arch => return Err(Error::other(format!("unsupported CPU {arch}"))),
        };
        let file = object::File::parse(data).map_err(Error::other)?;
        if file.format() != format
            || file.architecture() != architecture
            || file.is_64() == self.is_i686()
            || !file.is_little_endian()
            || !matches!(file.kind(), ObjectKind::Executable | ObjectKind::Dynamic)
        {
            return Err(Error::other(format!(
                "expected a {} {format:?} binary, found {:?} {:?} {:?}",
                self.arch(),
                file.format(),
                file.architecture(),
                file.kind()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_and_plugin_architectures_are_independent() -> io::Result<()> {
        let path = std::env::current_exe()?;
        Target::Native.verify_binary(&path)?;
        assert!(Target::Native.verify_image(b"not a module").is_err());
        assert_eq!(Target::Native.triple()?, None);
        if cfg!(target_pointer_width = "64") {
            assert!(Target::I686.verify_binary(&path).is_err());
        }
        let target = Target::I686;
        let vst = target.vst3_path("Sound");
        if cfg!(windows) {
            assert_eq!(target.triple()?, Some("i686-pc-windows-msvc"));
            assert_eq!(vst?, Path::new("Sound.vst3/Contents/x86-win/Sound.vst3"));
        } else if cfg!(target_os = "linux") {
            assert_eq!(target.triple()?, Some("i686-unknown-linux-gnu"));
            assert_eq!(vst?, Path::new("Sound.vst3/Contents/i686-linux/Sound.so"));
        } else {
            assert!(target.triple().is_err());
            assert!(vst.is_err());
        }
        Ok(())
    }
}
