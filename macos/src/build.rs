//! Each build unit has one DSP source module and two possible cdylib targets.
//! The all-effects registry is used by the packager and test hosts only.
use std::fmt::Write;
use std::fs;
use std::io;
use std::path::Path;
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

pub(super) fn compile(
    root: &Path,
    work: &Path,
    modules: &[&str],
    formats: &[&str],
) -> io::Result<()> {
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
    let status = Command::new(env!("CARGO"))
        .current_dir(work)
        .args([
            "build",
            "--offline",
            "--release",
            "--workspace",
            "--examples",
            "--target-dir",
            "build",
        ])
        .status()?;
    if !status.success() {
        return Err(io::Error::other("standalone compilation failed"));
    }
    Ok(())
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
