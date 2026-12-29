//! Build and verify one Rack 2 plug-in with the SDK selected by the caller.
//! The product owns its model list, native bridge, notices and SDK test host.
use crate::{Target, component, copy, reject_link, run};
use std::{
    collections::HashSet,
    env, fs,
    io::{self, Error},
    path::{Path, PathBuf},
    process::Command,
};

/// Product inputs for a native Rack build.
#[derive(Clone, Copy, Debug)]
pub struct Rack<'a> {
    /// Rack plug-in slug, also the distribution directory name.
    pub name: &'a str,
    /// Cargo package producing the static library, with its default library name.
    pub package: &'a str,
    /// Product build number. Rack reserves the major version for the SDK.
    pub version: &'a str,
    /// Fully expanded plugin.json with version `2.<build>.0`.
    pub manifest: &'a str,
}

impl Rack<'_> {
    /// Package under `dist/`, or verify an existing archive with the product's host.
    /// Set `RACK_DIR` to a Rack 2 SDK. The native Makefile receives `RUST_LIB`
    /// and implements `dist` and `verify`. Neither operation installs a module.
    ///
    /// # Errors
    /// Rejects the wrong platform, missing tools, invalid metadata, mismatched
    /// staged and archived files, and failures during build or verification.
    pub fn run(self, root: &Path, verify: bool) -> io::Result<()> {
        self.run_with_features(root, verify, &[])
    }

    /// Like [Self::run], enabling additional Cargo features in the static library.
    ///
    /// # Errors
    /// Propagates platform, SDK and archive checks as in [Self::run].
    pub fn run_with_features(self, root: &Path, verify: bool, features: &[&str]) -> io::Result<()> {
        self.stage(root, &root.join("dist"), verify, features)
    }

    /// Like [Self::run], using the caller's output directory for the package.
    ///
    /// # Errors
    /// Propagates platform, SDK and archive checks as in [Self::run].
    pub fn run_in(self, root: &Path, out: &Path, verify: bool) -> io::Result<()> {
        self.stage(root, out, verify, &[])
    }

    fn stage(self, root: &Path, out: &Path, verify: bool, features: &[&str]) -> io::Result<()> {
        let (platform, binary) = match (env::consts::OS, env::consts::ARCH) {
            ("macos", "aarch64") => ("mac-arm64", "plugin.dylib"),
            ("linux", "x86_64") => ("lin-x64", "plugin.so"),
            _ => return Err(Error::other("Rack requires macOS arm64 or Linux x64")),
        };
        let release = self.release()?;
        let sdk = PathBuf::from(
            env::var_os("RACK_DIR").ok_or_else(|| Error::other("set RACK_DIR to a Rack 2 SDK"))?,
        )
        .canonicalize()?;
        if !sdk.join("plugin.mk").is_file() {
            return Err(Error::other("missing Rack SDK plugin.mk"));
        }

        let dir = root.join("rack");
        let staged = dir.join("dist");
        let manifest = dir.join("plugin.json");
        let file = format!("{}-{release}-{platform}.vcvplugin", self.name);
        let packed = staged.join(&file);
        let published = out.join(file);
        for path in [&dir, &staged, &manifest, out, &published] {
            reject_link(path)?;
        }
        // Each product runs this from its native xtask in target/{debug,release}.
        let library = env::current_exe()?
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| Error::other("missing xtask target directory"))?
            .join("release")
            .join(format!("lib{}.a", self.package.replace('-', "_")));
        let mut make = Command::new("make");
        make.current_dir(&dir)
            .env("RACK_DIR", sdk)
            .env("RUST_LIB", library)
            .env("COPYFILE_DISABLE", "1");
        if !verify {
            let mut build = Command::new(env!("CARGO"));
            build.current_dir(root).args([
                "build",
                "--locked",
                "--release",
                "--lib",
                "-p",
                self.package,
            ]);
            crate::cargo_features(&mut build, features);
            run(&mut build)?;
            // The SDK uses this generated manifest to name the archive.
            fs::write(&manifest, self.manifest)?;
            run(make.arg("dist"))?;
        }
        if fs::read_to_string(&manifest)? != self.manifest {
            return Err(Error::other("Rack manifest does not match this release"));
        }
        self.check(&staged.join(self.name), &packed, binary)?;
        if verify {
            if fs::read(&published)? != fs::read(&packed)? {
                return Err(Error::other("Rack archive differs from the staging copy"));
            }
            run(make.arg("verify"))
        } else {
            copy(&packed, &published)?;
            println!("{}", published.display());
            Ok(())
        }
    }

    fn release(self) -> io::Result<String> {
        component(self.name)?;
        component(self.package)?;
        if self.version.is_empty() || !self.version.bytes().all(|c| c.is_ascii_digit()) {
            return Err(Error::other("expected a numeric Rack build number"));
        }
        let version = format!("2.{}.0", self.version);
        let manifest: serde_json::Value = serde_json::from_str(self.manifest)?;
        let mut slugs = HashSet::new();
        let modules = manifest["modules"]
            .as_array()
            .ok_or_else(|| Error::other("missing Rack models"))?;
        if manifest["slug"] != self.name
            || manifest["version"] != version
            || modules.is_empty()
            || !modules.iter().all(|m| {
                m["slug"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty() && slugs.insert(s))
            })
        {
            return Err(Error::other("wrong Rack identity, version or model list"));
        }
        Ok(version)
    }

    fn check(self, dir: &Path, packed: &Path, binary: &str) -> io::Result<()> {
        reject_link(packed)?;
        if fs::read_to_string(dir.join("plugin.json"))? != self.manifest {
            return Err(Error::other(
                "staged Rack metadata differs from this release",
            ));
        }
        // Test the same machine code and model list that the SDK put in the
        // archive. Read through stdout to avoid extracting files over the build.
        for file in ["plugin.json", binary] {
            let member = format!("{}/{file}", self.name);
            let output = Command::new("tar")
                .arg("-xOf")
                .arg(packed)
                .arg(&member)
                .output()?;
            if !output.status.success() || output.stdout != fs::read(dir.join(file))? {
                return Err(Error::other(format!(
                    "incorrect Rack archive member {member}"
                )));
            }
            if file == binary {
                Target::Native.verify_image(&output.stdout)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdk_major_and_unique_models_must_match_the_product() -> io::Result<()> {
        let rack = Rack {
            name: "Sound",
            package: "rs-sound-rack",
            version: "53",
            manifest: r#"{"slug":"Sound","version":"2.53.0","modules":[{"slug":"A"},{"slug":"B"}]}"#,
        };
        assert_eq!(rack.release()?, "2.53.0");
        assert!(
            Rack {
                name: "Other",
                ..rack
            }
            .release()
            .is_err()
        );
        assert!(
            Rack {
                version: "54",
                ..rack
            }
            .release()
            .is_err()
        );
        for models in ["[]", r#"[{"slug":"A"},{"slug":"A"}]"#, "[{}]"] {
            let manifest = format!(r#"{{"slug":"Sound","version":"2.53.0","modules":{models}}}"#);
            assert!(
                Rack {
                    manifest: &manifest,
                    ..rack
                }
                .release()
                .is_err()
            );
        }
        Ok(())
    }
}
