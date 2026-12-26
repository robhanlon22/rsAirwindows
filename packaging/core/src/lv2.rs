//! Independent metadata discovery with Lilv on a staged LV2 bundle.
//! Used by explicit validation only. Packaging itself does not require Lilv.
use crate::{Target, component, copy, reject_link, run};
use std::{
    io::{self, Error},
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
};

/// Stage a product's LV2 library and run its adjacent lv2_manifest exporter.
/// Only invoke this with trusted local build outputs.
///
/// # Errors
/// Rejects invalid paths, symlinks, mismatched architectures and exporter failures.
pub fn stage(file: &Path, dist: &Path, abi: Target, name: &str) -> io::Result<PathBuf> {
    component(name)?;
    let bundle = dist.join(format!("{name}.lv2"));
    let exporter = file.with_file_name("lv2_manifest");
    abi.verify_binary(file)?;
    abi.verify_binary(&exporter)?;
    reject_link(dist)?;
    reject_link(&bundle)?;
    for item in ["manifest.ttl", "plugin.ttl", "presets.ttl"] {
        reject_link(&bundle.join(item))?;
    }
    copy(file, bundle.join(format!("{name}.so")))?;
    run(Command::new(exporter).arg(&bundle))?;
    Ok(bundle)
}

/// Ask `lv2info` to describe one URI using only the selected bundle.
///
/// # Errors
/// Rejects invalid bundle paths, missing tools, undiscoverable plug-ins or
/// non-UTF-8 metadata.
pub fn info(bundle: &Path, uri: &str) -> io::Result<String> {
    discover(bundle, Command::new("lv2info").arg(uri))
}

/// List the plug-in URIs discovered by `lv2ls` in the selected bundle.
///
/// # Errors
/// Rejects invalid bundle paths, missing tools or non-UTF-8 output.
pub fn uris(bundle: &Path) -> io::Result<Vec<String>> {
    let output = discover(bundle, &mut Command::new("lv2ls"))?;
    Ok(output.lines().map(str::to_owned).collect())
}

fn discover(bundle: &Path, command: &mut Command) -> io::Result<String> {
    if !bundle.is_dir() || bundle.extension().is_none_or(|s| s != "lv2") {
        return Err(Error::other(format!(
            "expected an LV2 bundle: {}",
            bundle.display()
        )));
    }
    let name = bundle
        .file_name()
        .ok_or_else(|| Error::other("missing bundle name"))?;
    let root = tempfile::tempdir()?;
    symlink(bundle.canonicalize()?, root.path().join(name))?;
    let output = command
        .env("LC_ALL", "C")
        .env("LV2_PATH", root.path())
        .output()
        .map_err(|e| Error::new(e.kind(), format!("running {command:?}: {e}")))?;
    if !output.status.success() {
        return Err(Error::other(format!(
            "{command:?} failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    String::from_utf8(output.stdout).map_err(Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn exporter_cannot_write_through_a_link() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let dist = dir.path().join("dist");
        let bundle = dist.join("Sound.lv2");
        fs::create_dir_all(&bundle)?;
        let file = dir.path().join("module.so");
        let exporter = file.with_file_name("lv2_manifest");
        // Use a real native image to get past the ABI check. No process
        // should be launched and no partial bundle should be copied.
        let image = std::env::current_exe()?;
        symlink(&image, &file)?;
        symlink(&image, &exporter)?;
        let sentinel = dir.path().join("kept");
        fs::write(&sentinel, "keep")?;
        symlink(&sentinel, bundle.join("plugin.ttl"))?;
        let err = stage(&file, &dist, Target::Native, "Sound").expect_err("symlink");
        assert!(err.to_string().contains("symlink"));
        assert!(!bundle.join("Sound.so").exists());
        assert_eq!(fs::read_to_string(sentinel)?, "keep");
        Ok(())
    }

    #[test]
    #[ignore = "requires lilv-utils"]
    fn sees_only_the_requested_bundle() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let make = |name: &str| -> io::Result<_> {
            let bundle = dir.path().join(format!("{name}.lv2"));
            fs::create_dir(&bundle)?;
            fs::write(
                bundle.join("manifest.ttl"),
                format!(
                    r#"
                @prefix lv2: <http://lv2plug.in/ns/lv2core#> .
                @prefix doap: <http://usefulinc.com/ns/doap#> .
                <urn:test:{name}> a lv2:Plugin ; lv2:binary <test.so> ; doap:name "{name}" .
            "#
                ),
            )?;
            Ok(bundle)
        };
        let bundle = make("Selected")?;
        make("Other")?;
        assert_eq!(uris(&bundle)?, ["urn:test:Selected"]);
        assert!(info(&bundle, "urn:test:Selected")?.contains("Selected"));
        assert!(info(&bundle, "urn:test:Other").is_err());
        assert!(uris(dir.path()).is_err());
        Ok(())
    }
}
