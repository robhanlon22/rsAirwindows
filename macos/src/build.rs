//! Each build unit has one DSP source module and two possible cdylib targets.
//! The all-effects registry is used by the packager and test hosts only.
use std::env;
use std::fmt::Write;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

fn write_changed(path: &Path, contents: &str) -> io::Result<()> {
    if fs::read_to_string(path).as_deref().ok() != Some(contents) {
        fs::write(path, contents)?;
    }
    Ok(())
}

fn unit(work: &Path, module: &str, formats: &[&str]) -> io::Result<()> {
    let dir = work.join("units").join(module);
    fs::create_dir_all(&dir)?;
    let manifest = unit_manifest(module, formats)?;
    write_changed(&dir.join("Cargo.toml"), &manifest)?;
    let source = format!(
        r#"#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports, reason = "each standalone uses a subset of the DSP helpers")]
#[path = "../../../../dsp/src/shared.rs"]
mod shared;
pub use shared::*;

#[path = "../../../../dsp/src/effects/{module}.rs"]
mod selected;
pub static CATALOG: &[Descriptor] = &[selected::DESCRIPTOR];
"#
    );
    write_changed(&dir.join("lib.rs"), &source)
}

fn unit_manifest(module: &str, formats: &[&str]) -> io::Result<String> {
    let mut manifest = format!(
        r#"[package]
name = "rs-{module}"
version = "{}"
edition = "2024"
publish = false

[lib]
name = "airwindows_dsp"
path = "lib.rs"
"#,
        env!("CARGO_PKG_VERSION")
    );

    for format in formats {
        write!(
            manifest,
            r#"
[[example]]
name = "{module}_{format}"
path = "../../../../{format}/src/lib.rs"
crate-type = ["cdylib"]
"#
        )
        .expect("writing to a String is infallible");
    }
    manifest.push_str("\n[dev-dependencies]\n");
    // Use the same locked dependencies and SDK feature sets as the test hosts.
    let (_, deps) = include_str!("../../Cargo.toml")
        .split_once("[workspace.dependencies]")
        .ok_or_else(|| io::Error::other("Cargo.toml is missing [workspace.dependencies]"))?;
    let deps = deps.split_once("\n[").map_or(deps, |(section, _)| section);
    manifest.push_str(deps);
    Ok(manifest)
}

// Cargo supplies CARGO_HOME to the packager. Encode each argument separately so
// spaces in a checkout, a registry path or a caller's flags survive the build.
fn standalone_flags(root: &Path, home: &Path, encoded: &str, plain: &str) -> String {
    let mut flags: Vec<_> = if encoded.is_empty() {
        plain.split_ascii_whitespace().collect()
    } else {
        encoded.split('\x1f').collect()
    };
    let registry = format!("--remap-path-prefix={}=/cargo", home.display());
    let checkout = format!("--remap-path-prefix={}=/rsAirwindows", root.display());
    flags.extend([
        registry.as_str(),
        checkout.as_str(),
        "-Clink-arg=-Wl,-headerpad_max_install_names",
        "-Clink-arg=-Wl,-dead_strip",
    ]);
    flags.join("\x1f")
}

pub(super) fn compile(
    root: &Path,
    work: &Path,
    modules: &[&str],
    formats: &[&str],
) -> io::Result<PathBuf> {
    let target = format!("{}-apple-darwin", env::consts::ARCH);
    let fetch = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["fetch", "--locked", "--target", &target])
        .status()?;
    if !fetch.success() {
        return Err(io::Error::other(
            "could not fetch locked plug-in dependencies",
        ));
    }

    let mut manifest = String::from("[workspace]\nresolver = \"3\"\nmembers = [\n");
    for module in modules {
        unit(work, module, formats)?;
        writeln!(manifest, "    \"units/{module}\",").expect("writing to a String is infallible");
    }
    manifest.push_str(
        r#"]

[profile.release]
opt-level = 3
codegen-units = 1
lto = "fat"
"#,
    );
    write_changed(&work.join("Cargo.toml"), &manifest)?;
    // Cargo replaces only the local package entries when resolving this
    // generated workspace offline. No registry updates during packaging.
    fs::copy(root.join("Cargo.lock"), work.join("Cargo.lock"))?;
    let home = env::var_os("CARGO_HOME").ok_or_else(|| io::Error::other("missing CARGO_HOME"))?;
    let flags = standalone_flags(
        root,
        Path::new(&home),
        &env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default(),
        &env::var("RUSTFLAGS").unwrap_or_default(),
    );
    let status = Command::new(env!("CARGO"))
        .current_dir(work)
        .env("CARGO_ENCODED_RUSTFLAGS", flags)
        .args([
            "build",
            "--offline",
            "--release",
            "--workspace",
            "--examples",
            "--target",
            &target,
            "--target-dir",
            "build",
        ])
        .status()?;
    if !status.success() {
        return Err(io::Error::other("standalone compilation failed"));
    }
    // Cargo nests cross-target artifacts under the target triple, even for
    // a native build. Stage only from the directory this command populated.
    Ok(work.join("build").join(target).join("release/examples"))
}

/// Inspect Cargo's transitive compiler inputs for the exact dylib before
/// stripping or signing. Shared helpers live outside the effects directory.
pub(super) fn audit(binary: &Path, module: &str) -> io::Result<()> {
    let deps = fs::read_to_string(binary.with_extension("d"))?;
    if !isolated(&deps, module) {
        return Err(io::Error::other(format!(
            "{} is not an isolated build of {module}",
            binary.display()
        )));
    }
    Ok(())
}

fn isolated(deps: &str, module: &str) -> bool {
    let mut effects = deps.split("/dsp/src/effects/").skip(1);
    effects
        .next()
        .and_then(|part| part.split_once(".rs"))
        .is_some_and(|(name, _)| name == module)
        && effects.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_manifests_exclude_command_line_tools() {
        let manifest = unit_manifest("slew4", &["au", "vst3"]).unwrap();
        assert!(manifest.contains("objc2-audio-toolbox"));
        assert!(manifest.contains("vst3 = "));
        assert!(!manifest.contains("clap"));
        assert!(!manifest.contains("xtask"));
    }

    #[test]
    fn standalone_flags_preserve_argument_boundaries_and_cargo_precedence() {
        let flags = |encoded, plain| {
            standalone_flags(
                Path::new("/my repo"),
                Path::new("/my cargo"),
                encoded,
                plain,
            )
        };
        let defaults = [
            "--remap-path-prefix=/my cargo=/cargo",
            "--remap-path-prefix=/my repo=/rsAirwindows",
            "-Clink-arg=-Wl,-headerpad_max_install_names",
            "-Clink-arg=-Wl,-dead_strip",
        ]
        .join("\x1f");
        assert_eq!(flags("", ""), defaults);
        assert_eq!(
            flags("", "  -C  opt-level=2  "),
            format!("-C\x1fopt-level=2\x1f{defaults}")
        );
        let encoded = "-L\x1f/path with spaces";
        assert_eq!(
            flags(encoded, "-C opt-level=0"),
            format!("{encoded}\x1f{defaults}")
        );
    }

    #[test]
    fn only_one_effect_is_allowed_in_each_compiler_dependency_list() {
        let deps = "out: dir\\ with\\ spaces/dsp/src/effects/slew4.rs /dsp/src/noise.rs";
        assert!(isolated(deps, "slew4"));
        assert!(!isolated(deps, "slew"));
        assert!(!isolated("out: /dsp/src/processor.rs", "slew4"));
        for other in ["mod", "slew3"] {
            assert!(!isolated(
                &format!("{deps} /dsp/src/effects/{other}.rs"),
                "slew4"
            ));
        }
    }
}
