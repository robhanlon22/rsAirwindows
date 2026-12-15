//! Build the selected effect crates' native cdylib examples and audit their inputs.
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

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

// Name the examples explicitly so an AU-only request never builds VST3 bundles.
fn select_targets(command: &mut Command, modules: &[&str], formats: &[&str]) {
    for module in modules {
        let package = format!("rs-{}", module.replace('_', "-"));
        command.arg("--package").arg(package);
        for format in formats {
            command.arg("--example").arg(format!("{module}_{format}"));
        }
    }
}

pub(super) fn compile(
    root: &Path,
    work: &Path,
    modules: &[&str],
    formats: &[&str],
) -> io::Result<PathBuf> {
    let target = format!("{}-apple-darwin", env::consts::ARCH);
    let home = env::var_os("CARGO_HOME").ok_or_else(|| io::Error::other("missing CARGO_HOME"))?;
    let flags = standalone_flags(
        root,
        Path::new(&home),
        &env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default(),
        &env::var("RUSTFLAGS").unwrap_or_default(),
    );
    let mut command = Command::new(env!("CARGO"));
    command
        .current_dir(root)
        .env("CARGO_ENCODED_RUSTFLAGS", flags)
        .args([
            "build",
            "--locked",
            "--profile",
            "plugin",
            "--target",
            &target,
            "--target-dir",
        ])
        .arg(work);
    select_targets(&mut command, modules, formats);
    if !command.status()?.success() {
        return Err(io::Error::other("standalone compilation failed"));
    }
    // An explicit target always puts the examples under the target triple.
    Ok(work.join(target).join("plugin/examples"))
}

/// Inspect the transitive compiler inputs of this dylib before signing it.
pub(super) fn audit(root: &Path, binary: &Path, module: &str, format: &str) -> io::Result<()> {
    let path = binary.with_extension("d");
    let deps = fs::read_to_string(&path)
        .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
    if !isolated(root, &deps, module, format) {
        return Err(io::Error::other(format!(
            "{} is not an isolated {format} build of {module}",
            binary.display()
        )));
    }
    Ok(())
}

fn isolated(root: &Path, deps: &str, module: &str, format: &str) -> bool {
    let Some((_, inputs)) = deps.split_once(": ") else {
        return false;
    };
    // Cargo writes absolute paths with escaped spaces. Strip the checkout
    // prefix first so even a checkout inside a "plugins" directory works.
    let prefix = format!("{}/", root.to_string_lossy().replace(' ', "\\ "));
    let effect = format!("plugins/{module}/");
    let entry = format!("examples/{format}.rs");
    let mut has_library = false;
    let mut has_entry = false;
    let mut rest = inputs.trim_ascii_start();
    while !rest.is_empty() {
        let Some(input) = rest.strip_prefix(&prefix) else {
            return false;
        };
        let (path, tail) = input
            .split_once(|c: char| c.is_ascii_whitespace())
            .unwrap_or((input, ""));
        rest = tail.trim_ascii_start();
        if path.contains("/../") {
            return false;
        }
        // Both adapters are dev-dependencies of the example targets.
        if path.starts_with("dsp/") || path.starts_with("au/") || path.starts_with("vst3/") {
            continue;
        }
        let Some(source) = path.strip_prefix(&effect) else {
            return false;
        };
        match source {
            "src/lib.rs" => has_library = true,
            name if name == entry => has_entry = true,
            name if name.starts_with("src/") => {}
            _ => return false,
        }
    }
    has_library && has_entry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_only_requested_packages_and_formats() {
        let mut command = Command::new("cargo");
        select_targets(&mut command, &["purest_gain", "slew4"], &["au"]);
        assert!(command.get_args().eq([
            "--package",
            "rs-purest-gain",
            "--example",
            "purest_gain_au",
            "--package",
            "rs-slew4",
            "--example",
            "slew4_au",
        ]));
        let mut command = Command::new("cargo");
        select_targets(&mut command, &["slew4"], &["au", "vst3"]);
        assert!(command.get_args().eq([
            "--package",
            "rs-slew4",
            "--example",
            "slew4_au",
            "--example",
            "slew4_vst3",
        ]));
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
    fn requires_the_selected_crate_and_format_and_rejects_other_effects() {
        let root = Path::new("/plugins/my checkout");
        let valid = |deps: &str| isolated(root, deps, "slew4", "au");
        let lib = r"/plugins/my\ checkout/plugins/slew4/src/lib.rs";
        let entry = r"/plugins/my\ checkout/plugins/slew4/examples/au.rs";
        let deps = format!("out: {lib} {entry} /plugins/my\\ checkout/dsp/src/lib.rs");
        assert!(valid(&deps));
        assert!(!valid(
            "out: plugins/slew4/src/lib.rs plugins/slew4/examples/au.rs"
        ));
        assert!(!valid(&format!("{deps} dsp/src/lib.rs")));
        assert!(!valid(&format!(
            "{deps} /plugins/my\\ checkout/dsp/../plugins/slew3/src/lib.rs"
        )));
        assert!(!valid(&format!("out: {lib}")));
        assert!(!valid(&format!("out: {entry}")));
        assert!(!valid(&format!("{deps} /other/plugins/slew3/src/lib.rs")));
        assert!(!isolated(root, &deps, "slew", "au"));
        assert!(!isolated(root, &deps, "slew4", "vst3"));
        for other in [
            "plugins/slew3/src/lib.rs",
            "plugins/slew4/examples/vst3.rs",
            "plugins/slew4/src/../../slew3/src/lib.rs",
            "catalog/src/lib.rs",
            "catalog/tests/catalog.rs",
            "xtask/src/lib.rs",
        ] {
            assert!(
                !valid(&format!("{deps} /plugins/my\\ checkout/{other}")),
                "{other}"
            );
        }
    }
}
