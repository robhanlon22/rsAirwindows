//! Shared desktop product builds. The caller supplies its product name, Cargo
//! package prefix and (on macOS) its bundle and Audio Component identities.
use crate::{Target, component, copy, notices, reject_link, run};
use std::{
    env, fs,
    io::{self, Error},
    path::{Path, PathBuf},
    process::Command,
};

/// Components available on the current operating system. Rack uses its own SDK.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Format {
    /// Standalone app, including its AUv3 extension on macOS.
    App,
    /// CLAP plug-in.
    Clap,
    /// VST3 plug-in.
    Vst3,
    /// LV2 bundle with a shared X11 editor.
    #[cfg(target_os = "linux")]
    Lv2,
    /// AUv2 component.
    #[cfg(target_os = "macos")]
    Au,
}

impl Format {
    const ALL: &[Self] = &[
        Self::App,
        Self::Clap,
        Self::Vst3,
        #[cfg(target_os = "linux")]
        Self::Lv2,
        #[cfg(target_os = "macos")]
        Self::Au,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Clap => "clap",
            Self::Vst3 => "vst3",
            #[cfg(target_os = "linux")]
            Self::Lv2 => "lv2",
            #[cfg(target_os = "macos")]
            Self::Au => "au",
        }
    }

    fn binary(self, name: &str, prefix: &str) -> String {
        use env::consts::{DLL_PREFIX, DLL_SUFFIX, EXE_SUFFIX};
        if self == Self::App {
            format!("{name}{EXE_SUFFIX}")
        } else {
            let stem = prefix.replace('-', "_");
            format!("{DLL_PREFIX}{stem}_{}{DLL_SUFFIX}", self.id())
        }
    }
}

fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// Consume the architecture switch for desktop tasks only. A repeated
/// switch stays in the arguments so the task can reject it.
pub fn target(task: Option<&str>, args: &mut Vec<String>) -> Target {
    if matches!(task, Some("package" | "verify" | "archive"))
        && let Some(i) = args.iter().position(|arg| arg == "--i686")
    {
        args.remove(i);
        Target::I686
    } else {
        Target::Native
    }
}

/// A product may check its own metadata with native Lilv before invoking
/// a test host compiled for the same architecture as the plug-ins.
#[derive(Debug)]
pub struct Verification {
    /// Cargo invocation, ready to run from the workspace root.
    pub host: Command,
    /// Directory to inspect when the user requested LV2 discovery.
    #[cfg(target_os = "linux")]
    pub lv2: Option<PathBuf>,
}

/// Validate the verify options and prepare a product's desktop test host.
///
/// # Errors
/// Rejects unsupported targets, unavailable LV2 checks and unknown options.
pub fn verification(
    root: &Path,
    target: Target,
    package: &str,
    args: &[String],
) -> io::Result<Verification> {
    verification_with_features(root, target, package, args, &[])
}

/// Prepare a verification host with the same Cargo features as the product.
/// Features apply to Cargo and do not become test host arguments.
///
/// # Errors
/// Rejects the same options as [verification].
pub fn verification_with_features(
    root: &Path,
    target: Target,
    package: &str,
    args: &[String],
    features: &[&str],
) -> io::Result<Verification> {
    let mut host = cargo();
    host.current_dir(root)
        .args(["run", "--locked", "-p", package]);
    if let Some(triple) = target.triple()? {
        host.args(["--target", triple]);
    }
    crate::cargo_features(&mut host, features);
    host.arg("--");
    #[cfg(target_os = "linux")]
    let mut lv2 = None;
    for arg in args {
        match arg.as_str() {
            "--gui" | "--debug" => {
                host.arg(arg);
            }
            #[cfg(target_os = "linux")]
            "--lv2-info" if lv2.is_none() => {
                lv2 = Some(distribution(
                    root,
                    target,
                    args.iter().any(|a| a == "--debug"),
                ));
            }
            #[cfg(not(target_os = "linux"))]
            "--lv2-info" => return Err(Error::other("LV2 discovery requires Linux")),
            _ => return Err(Error::other(format!("invalid verify option {arg}"))),
        }
    }
    if target.is_i686() {
        host.arg("--i686");
    }
    Ok(Verification {
        host,
        #[cfg(target_os = "linux")]
        lv2,
    })
}

/// Resolve an ordered, deduplicated selection after the caller handles --i686.
/// An empty list or "all" selects every applicable desktop component.
///
/// # Errors
/// Rejects unavailable formats and any request to build a 32-bit app.
pub fn formats(target: Target, args: &[String]) -> io::Result<Vec<Format>> {
    target.triple()?;
    let mut selected = Vec::new();
    let mut all = false;
    for arg in args {
        match arg.as_str() {
            "--debug" => {}
            "all" => all = true,
            _ => {
                let Some(&format) = Format::ALL.iter().find(|format| arg == format.id()) else {
                    return Err(Error::other(format!("unknown or unavailable format {arg}")));
                };
                if target.is_i686() && format == Format::App {
                    return Err(Error::other("the i686 build contains plug-ins only"));
                }
                if !selected.contains(&format) {
                    selected.push(format);
                }
            }
        }
    }
    if all || selected.is_empty() {
        return Ok(Format::ALL
            .iter()
            .copied()
            .filter(|f| !target.is_i686() || *f != Format::App)
            .collect());
    }
    Ok(selected)
}

/// Base distribution directory shared by the build, archive and test host.
#[must_use]
pub fn distribution(root: &Path, target: Target, debug: bool) -> PathBuf {
    let mut dist = root.join("dist");
    if debug {
        dist.push("debug");
    }
    if target.is_i686() {
        dist.push("i686");
    }
    dist
}

/// Build and stage the requested desktop formats from a native Cargo xtask.
/// The prefix names the Cargo packages, e.g. rs-meter for rs-meter-clap.
/// The app executable has the product name. On macOS it embeds the AUv3.
///
/// # Errors
/// Fails on invalid input, a failed build, architecture mismatch or staging error.
pub fn package(
    root: &Path,
    target: Target,
    args: &[String],
    name: &str,
    prefix: &str,
    #[cfg(target_os = "macos")] product: crate::macos::Desktop<'_>,
) -> io::Result<()> {
    package_with_features(
        root,
        target,
        args,
        name,
        prefix,
        &[],
        #[cfg(target_os = "macos")]
        product,
    )
}

/// Stage a desktop product with additional Cargo features on the selected formats.
/// Supply the same features to [verification_with_features] when testing.
///
/// # Errors
/// Propagates the build, target and staging errors of [package].
pub fn package_with_features(
    root: &Path,
    target: Target,
    args: &[String],
    name: &str,
    prefix: &str,
    features: &[&str],
    #[cfg(target_os = "macos")] product: crate::macos::Desktop<'_>,
) -> io::Result<()> {
    component(name)?;
    component(prefix)?;
    #[cfg(target_os = "macos")]
    if product.name != name {
        return Err(Error::other("inconsistent desktop product names"));
    }
    let debug = args.iter().any(|arg| arg == "--debug");
    let selected = formats(target, args)?;
    let mut artifacts = env::current_exe()?
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| Error::other("missing xtask target directory"))?
        .to_owned();
    let dist = distribution(root, target, debug);
    let mut build = cargo();
    build.current_dir(root).args(["build", "--locked"]);
    if let Some(triple) = target.triple()? {
        build.args(["--target", triple]);
        artifacts.push(triple);
    }
    artifacts.push(if debug { "debug" } else { "release" });
    if !debug {
        build.arg("--release");
    }
    for format in &selected {
        build.arg("-p").arg(format!("{prefix}-{}", format.id()));
    }
    #[cfg(target_os = "macos")]
    if selected.contains(&Format::App) {
        build.arg("-p").arg(format!("{prefix}-auv3"));
    }
    crate::cargo_features(&mut build, features);
    run(&mut build)?;
    for dir in dist.ancestors().take_while(|d| *d != root) {
        reject_link(dir)?;
    }
    fs::create_dir_all(&dist)?;
    for format in selected {
        let file = artifacts.join(format.binary(name, prefix));
        target.verify_binary(&file)?;
        #[cfg(target_os = "macos")]
        let artifact = product.bundle(root, &file, &dist, format.id())?;
        #[cfg(not(target_os = "macos"))]
        let artifact = portable(&file, &dist, target, format, name)?;
        println!("{}", artifact.display());
    }
    copy(&root.join("INSTALL.txt"), dist.join("INSTALL.txt"))?;
    notices(root, &dist)
}

#[cfg(not(target_os = "macos"))]
fn portable(
    file: &Path,
    dist: &Path,
    abi: Target,
    format: Format,
    name: &str,
) -> io::Result<PathBuf> {
    let path = match format {
        Format::App => dist.join(format!("{name}{}", env::consts::EXE_SUFFIX)),
        Format::Clap => dist.join(format!("{name}.clap")),
        Format::Vst3 => dist.join(abi.vst3_path(name)?),
        #[cfg(target_os = "linux")]
        Format::Lv2 => return crate::lv2::stage(file, dist, abi, name),
    };
    for dir in path.ancestors().skip(1).take_while(|d| *d != dist) {
        reject_link(dir)?;
    }
    copy(file, &path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verification_keeps_the_host_and_plugins_on_the_same_target() -> io::Result<()> {
        let mut args = vec!["--gui".into(), "--i686".into(), "--debug".into()];
        let root = Path::new("root");
        assert_eq!(target(Some("test"), &mut args), Target::Native);
        assert!(verification(root, Target::Native, "probe", &args).is_err());
        let selected = target(Some("verify"), &mut args);
        assert_eq!(selected, Target::I686);
        let check = verification(root, Target::Native, "probe", &args)?;
        assert_eq!(check.host.get_current_dir(), Some(root));
        let mut native = vec!["run", "--locked", "-p", "probe", "--", "--gui", "--debug"];
        if cfg!(target_arch = "x86") {
            native.push("--i686");
        }
        assert!(check.host.get_args().eq(native));
        if let Ok(Some(triple)) = selected.triple() {
            let check = verification(root, selected, "probe", &args)?;
            assert!(check.host.get_args().eq([
                "run", "--locked", "-p", "probe", "--target", triple, "--", "--gui", "--debug",
                "--i686"
            ]));
        }
        args.insert(0, "--lv2-info".into());
        let check = verification(root, Target::Native, "probe", &args);
        #[cfg(target_os = "linux")]
        {
            let check = check?;
            assert_eq!(check.lv2, Some(distribution(root, Target::Native, true)));
            assert!(!check.host.get_args().any(|arg| arg == "--lv2-info"));
        }
        #[cfg(not(target_os = "linux"))]
        assert!(check.is_err());
        args.push("--lv2-info".into());
        assert!(verification(root, Target::Native, "probe", &args).is_err());
        Ok(())
    }

    #[test]
    fn optional_features_apply_to_cargo_before_verification_arguments() -> io::Result<()> {
        let check = verification_with_features(
            Path::new("root"),
            Target::Native,
            "probe",
            &["--debug".into()],
            &["extras", "meters"],
        )?;
        let mut args = check.host.get_args().skip(4);
        for expected in ["--features=extras", "--features=meters", "--", "--debug"] {
            assert_eq!(args.next(), Some(std::ffi::OsStr::new(expected)));
        }
        Ok(())
    }

    #[test]
    fn availability_and_order() -> io::Result<()> {
        let target = Target::Native;
        assert_eq!(
            formats(target, &["vst3".into(), "clap".into(), "vst3".into()])?,
            [Format::Vst3, Format::Clap]
        );
        assert_eq!(
            formats(target, &[])?,
            formats(target, &["all".into(), "--debug".into()])?
        );
        assert_eq!(
            formats(target, &[])?.contains(&Format::App),
            !target.is_i686()
        );
        for arg in ["--other", "rack", "auv3"] {
            assert!(formats(target, &[arg.into()]).is_err());
        }
        let prefix = env::consts::DLL_PREFIX;
        let suffix = env::consts::DLL_SUFFIX;
        assert_eq!(
            Format::Vst3.binary("Sound", "rs-sound"),
            format!("{prefix}rs_sound_vst3{suffix}")
        );
        Ok(())
    }

    #[test]
    fn x86_is_separate_and_plugins_only() -> io::Result<()> {
        let target = Target::I686;
        assert!(formats(target, &["all".into(), "app".into()]).is_err());
        let root = Path::new("root");
        assert_eq!(
            distribution(root, target, true),
            root.join("dist/debug/i686")
        );
        assert_eq!(distribution(root, target, false), root.join("dist/i686"));
        if target.triple().is_ok() {
            assert_eq!(formats(target, &[])?, Format::ALL[1..]);
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn stage_one_vst3_width_without_clobbering_another() -> io::Result<()> {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir()?;
        let src = root.path().join("source");
        fs::write(&src, "test module")?;
        let dist = root.path().join("dist");
        let other = dist.join("Sound.vst3/Contents/x86_64-linux/Sound.so");
        fs::create_dir_all(other.parent().expect("VST3 directory"))?;
        fs::write(&other, "different module")?;
        let path = portable(&src, &dist, Target::I686, Format::Vst3, "Sound")?;
        assert_eq!(fs::read_to_string(other)?, "different module");
        assert_eq!(fs::read_to_string(path)?, "test module");
        symlink(root.path(), dist.join("Other.vst3"))?;
        assert!(portable(&src, &dist, Target::I686, Format::Vst3, "Other").is_err());
        assert!(!root.path().join("Contents").exists());
        Ok(())
    }
}
