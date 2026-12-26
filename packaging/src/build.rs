//! Build isolated plug-in libraries and audit their compiler inputs.
use airwindows_catalog::Entry;
use airwindows_packaging::Target;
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
    flags.extend([registry.as_str(), checkout.as_str()]);
    if cfg!(target_os = "macos") {
        // rustc's debuginfo stripping can discard the padding after an odd
        // indirect symbol count (rust-lang/rust#157750). Strip only the
        // staged file with Apple's tool, preserving the linker's alignment.
        flags.extend([
            "-Cstrip=none",
            "-Clink-arg=-Wl,-headerpad_max_install_names",
            "-Clink-arg=-Wl,-dead_strip",
        ]);
    } else {
        flags.push("-Cstrip=symbols");
    }
    flags.join("\x1f")
}

// A feature applies to all selected packages in this one Cargo invocation.
// Separate target directories prevent the second format replacing the first.
fn select_targets(command: &mut Command, effects: &[Entry], format: &str) {
    command.args(["--lib", "--no-default-features", "--features", format]);
    for effect in effects {
        command.arg("--package").arg(effect.package_name());
    }
}

#[derive(Debug)]
pub(super) struct Artifacts {
    root: PathBuf,
    target: String,
}

impl Artifacts {
    pub(super) fn binary(&self, effect: Entry, format: &str) -> PathBuf {
        self.root
            .join(format)
            .join(&self.target)
            .join("plugin")
            .join(effect.library_name())
    }
}

pub(super) fn compile(
    root: &Path,
    work: &Path,
    effects: &[Entry],
    formats: &[&str],
    target: Target,
) -> io::Result<Artifacts> {
    let target = target.triple()?.unwrap_or(env!("NATIVE_TARGET")).to_owned();
    let home = env::var_os("CARGO_HOME").ok_or_else(|| io::Error::other("missing CARGO_HOME"))?;
    let flags = standalone_flags(
        root,
        Path::new(&home),
        &env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default(),
        &env::var("RUSTFLAGS").unwrap_or_default(),
    );
    for &format in formats {
        let mut command = Command::new(env!("CARGO"));
        command
            .current_dir(root)
            .env("CARGO_ENCODED_RUSTFLAGS", &flags)
            .args([
                "build",
                "--locked",
                "--profile",
                "plugin",
                "--target",
                &target,
                "--target-dir",
            ])
            .arg(work.join(format));
        select_targets(&mut command, effects, format);
        if !command.status()?.success() {
            return Err(io::Error::other(format!(
                "standalone {format} compilation failed"
            )));
        }
    }
    Ok(Artifacts {
        root: work.to_path_buf(),
        target,
    })
}

/// Inspect the transitive compiler inputs of this dylib before signing it.
pub(super) fn audit(
    root: &Path,
    binary: &Path,
    module: &str,
    format: &str,
    target: Target,
) -> io::Result<()> {
    let path = binary.with_extension("d");
    let deps = fs::read_to_string(&path)
        .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
    if !isolated(root, &deps, module, format, target) {
        return Err(io::Error::other(format!(
            "{} is not an isolated {format} build of {module}",
            binary.display()
        )));
    }
    Ok(())
}

fn isolated(root: &Path, deps: &str, module: &str, format: &str, target: Target) -> bool {
    // Cargo escapes spaces in dep-info but leaves Windows separators and
    // drive letters intact. Normalize separators before checking boundaries.
    let deps = deps.replace("\\ ", " ").replace('\\', "/");
    let Some((_, inputs)) = deps.split_once(": ") else {
        return false;
    };
    // Cargo writes absolute paths with escaped spaces. Strip the checkout
    // prefix first so even a checkout inside a "plugins" directory works.
    let prefix = format!("{}/", root.to_string_lossy().replace('\\', "/"));
    let effect = format!("plugins/{module}/");
    let adapter = format!("{format}/src/");
    let core = format!("{format}/core/src/");
    let mut has_adapter = false;
    let mut has_library = false;
    let mut has_metadata = false;
    let editor = airwindows_catalog::entries().any(|e| e.module == module && e.has_editor());
    let mut has_layout = false;
    let mut has_surface = false;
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
        if path.starts_with("editor/bridge/src/") || path.starts_with(&core) {
            continue;
        }
        if editor
            && (cfg!(target_os = "linux") || target.is_i686())
            && path.starts_with("gpui/baseview/src/")
        {
            continue;
        }
        if editor && (path.starts_with("editor/src/") || path.starts_with("gpui/src/")) {
            has_layout |= path == "editor/src/lib.rs";
            has_surface |= path == "gpui/src/lib.rs";
            continue;
        }
        if path.starts_with("dsp/src/") || path == "dsp/tables/src/lib.rs" {
            continue;
        }
        if let Some(source) = path.strip_prefix(&adapter) {
            has_adapter |= source == "lib.rs";
            continue;
        }
        let Some(source) = path.strip_prefix(&effect) else {
            return false;
        };
        match source {
            "src/lib.rs" => has_library = true,
            "src/metadata.rs" => has_metadata = true,
            name if name.starts_with("src/") => {}
            _ => return false,
        }
    }
    has_library && has_metadata && has_adapter && (!editor || (has_layout && has_surface))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_only_requested_packages_and_formats() {
        let mut command = Command::new("cargo");
        let effects: Vec<_> = airwindows_catalog::select(&["PurestGain".into(), "Slew4".into()])
            .expect("known effect names")
            .collect();
        select_targets(&mut command, &effects, "au");
        assert!(command.get_args().eq([
            "--lib",
            "--no-default-features",
            "--features",
            "au",
            "--package",
            "rs-purest-gain",
            "--package",
            "rs-slew4",
        ]));
        let artifacts = Artifacts {
            root: "target/standalone".into(),
            target: env!("NATIVE_TARGET").into(),
        };
        for &format in xtask::NATIVE_FORMATS {
            let expected = Path::new("target/standalone")
                .join(format)
                .join(env!("NATIVE_TARGET"))
                .join("plugin")
                .join(effects[1].library_name());
            assert_eq!(artifacts.binary(effects[1], format), expected);
        }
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
            #[cfg(target_os = "macos")]
            "-Cstrip=none",
            #[cfg(target_os = "macos")]
            "-Clink-arg=-Wl,-headerpad_max_install_names",
            #[cfg(target_os = "macos")]
            "-Clink-arg=-Wl,-dead_strip",
            #[cfg(not(target_os = "macos"))]
            "-Cstrip=symbols",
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
    fn windows_drive_letters_and_escaped_spaces_are_part_of_the_checkout() {
        let root = Path::new(r"C:\my repo");
        let deps = r"C:\out\rs_test.dll: C:\my\ repo\plugins\test\src\lib.rs C:\my\ repo\plugins\test\src\metadata.rs C:\my\ repo\clap\src\lib.rs";
        assert!(isolated(root, deps, "test", "clap", Target::Native));
        assert!(!isolated(root, deps, "test", "vst3", Target::Native));
    }

    #[test]
    fn only_the_matching_format_core_may_accompany_its_adapter() {
        let root = Path::new("/repo");
        let sources = "out: /repo/plugins/test/src/lib.rs /repo/plugins/test/src/metadata.rs";
        for format in ["au", "vst3", "clap"] {
            let valid = |deps: &str| isolated(root, deps, "test", format, Target::Native);
            let deps = format!("{sources} /repo/{format}/core/src/lib.rs");
            assert!(!valid(&deps));
            let deps = format!("{deps} /repo/{format}/src/lib.rs");
            assert!(valid(&deps));
            assert!(!valid(&format!(
                "{deps} /repo/{format}/core/tests/check.rs"
            )));
            for other in ["au", "vst3", "clap"].into_iter().filter(|s| *s != format) {
                assert!(!valid(&format!("{deps} /repo/{other}/core/src/lib.rs")));
            }
        }
    }

    #[test]
    fn console_binaries_require_the_editor_and_the_standalone_bridge() {
        let root = Path::new("/repo");
        let valid = |deps: &str| isolated(root, deps, "console_x3", "vst3", Target::Native);
        let binary = "out: /repo/plugins/console_x3/src/lib.rs /repo/plugins/console_x3/src/metadata.rs /repo/vst3/src/lib.rs /repo/editor/bridge/src/lib.rs";
        assert!(!valid(binary));
        assert!(!valid(&format!("{binary} /repo/editor/src/lib.rs")));
        assert!(!valid(&format!("{binary} /repo/gpui/src/lib.rs")));
        let full = format!("{binary} /repo/editor/src/lib.rs /repo/gpui/src/lib.rs");
        assert!(valid(&full));
        let patched = format!("{full} /repo/gpui/baseview/src/upstream/lib.rs");
        assert!(isolated(root, &patched, "console_x3", "vst3", Target::I686));
        assert_eq!(
            valid(&patched),
            cfg!(any(target_os = "linux", target_arch = "x86"))
        );
        assert!(!isolated(
            root,
            &patched.replace("console_x3", "slew4"),
            "slew4",
            "vst3",
            Target::I686
        ));
    }

    #[test]
    fn requires_the_selected_crate_and_format_and_rejects_other_effects() {
        let root = Path::new("/plugins/my checkout");
        let valid = |deps: &str| isolated(root, deps, "slew4", "au", Target::Native);
        let lib = r"/plugins/my\ checkout/plugins/slew4/src/lib.rs";
        let meta = r"/plugins/my\ checkout/plugins/slew4/src/metadata.rs";
        let adapter = r"/plugins/my\ checkout/au/src/lib.rs";
        let deps = format!("out: {lib} {meta} {adapter} /plugins/my\\ checkout/dsp/src/lib.rs");
        assert!(valid(&deps));
        assert!(valid(&format!(
            "{deps} /plugins/my\\ checkout/dsp/tables/src/lib.rs"
        )));
        assert!(!valid(
            "out: plugins/slew4/src/lib.rs plugins/slew4/src/metadata.rs"
        ));
        assert!(!valid(&format!("{deps} dsp/src/lib.rs")));
        assert!(!valid(&format!(
            "{deps} /plugins/my\\ checkout/dsp/../plugins/slew3/src/lib.rs"
        )));
        assert!(!valid(&format!("out: {lib}")));
        assert!(!valid(&format!("out: {meta} {adapter}")));
        assert!(!valid(&format!("out: {lib} {adapter}")));
        assert!(!valid(&format!("out: {lib} {meta}")));
        assert!(!valid(&format!("{deps} /other/plugins/slew3/src/lib.rs")));
        assert!(!isolated(root, &deps, "slew", "au", Target::Native));
        assert!(!isolated(root, &deps, "slew4", "vst3", Target::Native));
        for other in [
            "plugins/slew3/src/lib.rs",
            "plugins/slew4/examples/vst3.rs",
            "vst3/src/lib.rs",
            "plugins/slew4/src/../../slew3/src/lib.rs",
            "dsp/tables/tests/other.rs",
            "editor/src/lib.rs",
            "gpui/src/lib.rs",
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
