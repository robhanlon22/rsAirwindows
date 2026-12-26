//! Stage and verify per-effect plug-ins and whole-catalog packages.
#![forbid(unsafe_code)]

mod archive;
mod build;
#[cfg(target_os = "macos")]
mod bundle;
#[cfg(not(target_os = "macos"))]
#[path = "portable.rs"]
mod bundle;
#[cfg(target_os = "linux")]
mod lv2;

use airwindows_catalog::{CATALOG, Entry, select};
use airwindows_packaging::Target;
use clap::Parser;
use object::{NameOrOrdinal, Object};
use std::fs;
use std::io::{self, Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::thread;
use xtask::Package;

fn export_names<'a>(image: &impl Object<'a>) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for export in image.exports().map_err(Error::other)? {
        let export = export.map_err(Error::other)?;
        let NameOrOrdinal::Name(name) = export.name() else {
            return Err(Error::other("unnamed plug-in export"));
        };
        names.push(std::str::from_utf8(name).map_err(Error::other)?.to_owned());
    }
    names.sort_unstable();
    Ok(names)
}

struct Selection {
    target: Target,
    formats: &'static [&'static str],
    out: PathBuf,
    effects: Vec<Entry>,
}

impl Selection {
    fn resolve(args: &Package) -> io::Result<Self> {
        args.validate()?;
        let target = args.target();
        let formats = args.formats();
        // A trailing slash can cause lstat to follow the final link.
        let out = args.out.components().collect();
        let effects = select(&args.effects).map_err(Error::other)?.collect();
        Ok(Self {
            target,
            formats,
            out,
            effects,
        })
    }

    fn stage(&self, root: &Path, work: &Path, staging: &Path) -> io::Result<()> {
        for name in archive::DOCUMENTS {
            fs::copy(root.join(name), staging.join(name))?;
        }
        #[cfg(target_os = "macos")]
        if self.formats == ["auv3"] {
            return bundle::auv3(root, &staging.join("auv3"));
        }
        #[cfg(target_os = "linux")]
        if self.formats == ["lv2"] {
            return lv2::stage(root, &staging.join("lv2"), self.target);
        }
        let binaries = build::compile(root, work, &self.effects, self.formats, self.target)?;
        let binaries = &binaries;
        // Each worker owns a distinct set of bundles. Bound concurrent invocations
        // of Apple's signing tools independently of the number of processors.
        let workers = thread::available_parallelism()?.get().min(8);
        thread::scope(|scope| {
            let tasks: Vec<_> = self
                .effects
                .chunks(self.effects.len().div_ceil(workers))
                .map(|chunk| {
                    scope.spawn(move || -> io::Result<()> {
                        for &effect in chunk {
                            for &format in self.formats {
                                let binary = binaries.binary(effect, format);
                                build::audit(root, &binary, effect.module, format, self.target)?;
                                bundle::package(
                                    self.target,
                                    root,
                                    &binary,
                                    &staging.join(format),
                                    format,
                                    effect,
                                )?;
                            }
                        }
                        Ok(())
                    })
                })
                .collect();
            // Join every worker, even after a failure. A panic in an unjoined
            // worker would otherwise unwind the entire scope.
            let mut result = Ok(());
            for task in tasks {
                let batch = task
                    .join()
                    .unwrap_or_else(|_| Err(Error::other("bundle worker panicked")));
                result = result.and(batch);
            }
            result
        })
    }

    fn archive_name(&self, format: &str) -> String {
        let arch = self.target.arch();
        let subset = if self.effects.len() < CATALOG.len() {
            "-selection"
        } else {
            ""
        };
        let os = match std::env::consts::OS {
            "macos" => "macOS",
            "windows" => "Windows",
            "linux" => "Linux",
            other => other,
        };
        format!("rsAirwindows-{format}{subset}-{os}-{arch}.zip")
    }

    fn preflight(&self) -> io::Result<Vec<(&'static str, Vec<PathBuf>)>> {
        // Check every selected format before moving even the first bundle.
        check_directory(&self.out)?;
        let mut plans = Vec::new();
        for &format in self.formats {
            let directory = self.out.join(format);
            check_directory(&directory)?;
            let extension = if format == "au" { "component" } else { format };
            let names = match format {
                #[cfg(target_os = "macos")]
                "auv3" => vec![bundle::preflight_app(&directory)?],
                #[cfg(target_os = "linux")]
                "lv2" => vec![lv2::preflight(&directory, self.target)?],
                _ => self
                    .effects
                    .iter()
                    .map(|effect| {
                        bundle::preflight(self.target, &directory, format, effect.metadata)
                    })
                    .collect::<io::Result<_>>()?,
            };
            archive::check(
                &self.out.join(self.archive_name(format)),
                format,
                extension,
                self.target,
            )?;
            plans.push((format, names));
        }
        Ok(plans)
    }

    fn publish(&self, staging: &Path) -> io::Result<()> {
        for &format in self.formats {
            let file = self.archive_name(format);
            let zip = staging.join(&file);
            // Archive only this invocation's selection, even if the user has a
            // larger set in dist from a previous run.
            archive::create(staging, &zip, format)?;
        }
        for (format, names) in self.preflight()? {
            let file = self.archive_name(format);
            let zip = staging.join(&file);
            let destination = self.out.join(format);
            if !check_directory(&destination)? {
                fs::create_dir(&destination)?;
            }
            for name in names {
                replace_bundle(
                    &staging.join(format).join(&name),
                    &destination.join(&name),
                    &staging.join(PREVIOUS),
                )?;
            }
            let archive = self.out.join(file);
            fs::rename(zip, &archive)?;
            println!(
                "{} {format} effects in {}",
                self.effects.len(),
                archive.display()
            );
        }
        Ok(())
    }
}

// Unlike exists(), this treats a dangling symlink as an occupied path.
// Keep at most one previous bundle, and only until its replacement is in place.
const PREVIOUS: &str = "previous";

fn replace_bundle(staged: &Path, current: &Path, previous: &Path) -> io::Result<()> {
    let Some(kind) = existing(current)? else {
        if let Some(parent) = current.parent() {
            fs::create_dir_all(parent)?;
        }
        return fs::rename(staged, current);
    };
    if kind.is_file() && staged.is_file() {
        return fs::rename(staged, current);
    }
    if !kind.is_dir() || staged.is_file() {
        return Err(conflict(current));
    }
    fs::rename(current, previous)?;
    if let Err(error) = fs::rename(staged, current) {
        fs::rename(previous, current).map_err(|restore| {
            Error::other(format!("failed to replace {} ({error}) and restore it ({restore}). The prior bundle is at {}",current.display(), previous.display()))
        })?;
        return Err(error);
    }
    remove_tree(previous)
}

fn existing(path: &Path) -> io::Result<Option<fs::FileType>> {
    match fs::symlink_metadata(path) {
        Ok(info) => Ok(Some(info.file_type())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn conflict(path: &Path) -> Error {
    Error::new(
        ErrorKind::AlreadyExists,
        format!("refusing to replace unrelated output {}", path.display()),
    )
}

fn check_directory(path: &Path) -> io::Result<bool> {
    match existing(path)? {
        None => Ok(false),
        Some(kind) if kind.is_dir() => Ok(true),
        _ => Err(conflict(path)),
    }
}

fn lock_build(work: &Path) -> io::Result<fs::File> {
    let path = work.join("package.lock");
    let context = |error: Error| Error::new(error.kind(), format!("{}: {error}", path.display()));
    let lock = fs::File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&path)
        .map_err(context)?;
    lock.try_lock().map_err(|error| match error {
        fs::TryLockError::WouldBlock => Error::new(
            ErrorKind::WouldBlock,
            "another standalone build is in progress",
        ),
        fs::TryLockError::Error(error) => context(error),
    })?;
    Ok(lock)
}

fn main() -> io::Result<()> {
    let selection = Selection::resolve(&Package::parse())?;
    check_directory(&selection.out)?;
    let root = std::env::current_dir()?;
    let work = root.join("target/standalone");
    fs::create_dir_all(&work)?;
    let _lock = lock_build(&work)?;
    if selection.formats == ["rack"] {
        return airwindows_package::rack::run(&root, &selection.out, false);
    }
    fs::create_dir_all(&selection.out)?;
    with_staging(&selection.out, |staging| {
        selection.stage(&root, &work, staging)?;
        selection.publish(staging)
    })
}

fn with_staging(out: &Path, publish: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let staging = out.join(format!(".rs-build-{}", std::process::id()));
    fs::create_dir(&staging)?;
    let result = publish(&staging);
    // A failed restore can leave this directory holding the only copy.
    // Always clean ordinary build, signing, zip and preflight failures.
    if result.is_err() && existing(&staging.join(PREVIOUS))?.is_some() {
        return result;
    }
    let cleanup = remove_tree(&staging);
    match (result, cleanup) {
        (Err(error), Err(cleanup)) => Err(Error::other(format!(
            "{error}. Failed to clean {}: {cleanup}",
            staging.display()
        ))),
        (Err(error), Ok(())) => Err(error),
        (Ok(()), cleanup) => cleanup,
    }
}

fn remove_tree(path: &Path) -> io::Result<()> {
    // Finder can create a .DS_Store after the directory walk but before
    // the final rmdir. Retry that race once on our private staging tree.
    match fs::remove_dir_all(path) {
        Err(e) if e.kind() == ErrorKind::DirectoryNotEmpty => fs::remove_dir_all(path),
        result => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "macos")]
    use std::os::unix::fs::symlink;

    fn temporary(test: impl FnOnce(&Path, &Selection) -> io::Result<()>) -> io::Result<()> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "rs-publish-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir)?;
        let mut selection = Selection::resolve(
            &Package::try_parse_from([
                "package",
                if cfg!(target_os = "macos") {
                    "both"
                } else {
                    "all"
                },
                "Slew4",
            ])
            .unwrap(),
        )?;
        selection.out = dir.join("output");
        fs::create_dir(&selection.out)?;
        let result = test(&dir, &selection);
        fs::remove_dir_all(dir)?;
        result
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn auv3_is_one_native_catalog_with_its_own_identity() -> io::Result<()> {
        for invalid in ["Slew4", "--i686"] {
            let args = Package::try_parse_from(["package", "auv3", invalid]).unwrap();
            assert!(Selection::resolve(&args).is_err());
        }
        temporary(|_, prior| {
            let args = Package::try_parse_from(["package", "auv3"]).unwrap();
            let mut selection = Selection::resolve(&args)?;
            selection.out.clone_from(&prior.out);
            assert_eq!(selection.effects.len(), CATALOG.len());
            assert_eq!(
                selection.preflight()?,
                [("auv3", vec![PathBuf::from("rsAirwindows.app")])]
            );
            let app = selection.out.join("auv3/rsAirwindows.app/Contents");
            let extension = app.join("PlugIns/rsAirwindowsAUv3.appex/Contents");
            fs::create_dir_all(&extension)?;
            let plist = |id| format!("<key>CFBundleIdentifier</key><string>{id}</string>");
            let write = |dir: &Path, id| fs::write(dir.join("Info.plist"), plist(id));
            write(&app, "unrelated")?;
            write(&extension, "rsAirwindows.Suite.app.auv3")?;
            assert!(selection.preflight().is_err());
            write(&app, "rsAirwindows.Suite.app")?;
            assert!(selection.preflight().is_ok());
            write(&extension, "unrelated")?;
            assert!(selection.preflight().is_err());
            assert_eq!(
                fs::read_to_string(extension.join("Info.plist"))?,
                plist("unrelated")
            );
            Ok(())
        })
    }

    #[test]
    fn failed_stage_removes_partial_files_and_preserves_other_directories() -> io::Result<()> {
        temporary(|_, selection| {
            let other = selection.out.join(".rs-build-other");
            fs::create_dir(&other)?;
            let result = with_staging(&selection.out, |staging| {
                fs::create_dir(staging.join("au"))?;
                fs::write(staging.join("au/partial"), b"incomplete")?;
                Err(Error::other("signing failed"))
            });
            assert_eq!(
                result.expect_err("failed stage").to_string(),
                "signing failed"
            );
            assert!(other.exists());
            assert_eq!(fs::read_dir(&selection.out)?.count(), 1);
            Ok(())
        })
    }

    #[test]
    fn a_flat_library_cannot_replace_a_directory_created_after_preflight() -> io::Result<()> {
        temporary(|_, selection| {
            let current = selection.out.join("rsSlew4.clap");
            fs::create_dir(&current)?;
            fs::write(current.join("marker"), "original")?;
            let result = with_staging(&selection.out, |staging| {
                let staged = staging.join("library");
                fs::write(&staged, "plug-in")?;
                replace_bundle(&staged, &current, &staging.join(PREVIOUS))
            });
            assert_eq!(
                result.expect_err("unrelated directory").kind(),
                ErrorKind::AlreadyExists
            );
            assert_eq!(fs::read_to_string(current.join("marker"))?, "original");
            Ok(())
        })
    }

    #[test]
    fn failed_replacement_restores_the_existing_bundle_before_cleanup() -> io::Result<()> {
        temporary(|_, selection| {
            let current = selection.out.join("rsSlew4.component");
            fs::create_dir(&current)?;
            fs::write(current.join("marker"), "original")?;
            let result = with_staging(&selection.out, |staging| {
                replace_bundle(&staging.join("missing"), &current, &staging.join(PREVIOUS))
            });
            assert_eq!(
                result.expect_err("missing replacement").kind(),
                ErrorKind::NotFound
            );
            assert_eq!(fs::read_to_string(current.join("marker"))?, "original");
            assert_eq!(fs::read_dir(&selection.out)?.count(), 1);
            Ok(())
        })
    }

    #[test]
    fn incomplete_restore_keeps_the_only_remaining_copy() -> io::Result<()> {
        temporary(|_, selection| {
            let result = with_staging(&selection.out, |staging| {
                fs::create_dir(staging.join(PREVIOUS))?;
                fs::write(staging.join(PREVIOUS).join("marker"), "original")?;
                Err(Error::other("restore failed"))
            });
            assert!(result.is_err());
            let staging = selection
                .out
                .join(format!(".rs-build-{}", std::process::id()));
            assert_eq!(
                fs::read_to_string(staging.join(PREVIOUS).join("marker"))?,
                "original"
            );
            Ok(())
        })
    }

    #[test]
    fn build_lock_preserves_the_file_and_distinguishes_contention() -> io::Result<()> {
        temporary(|dir, _| {
            let path = dir.join("package.lock");
            fs::write(&path, "existing")?;
            let first = lock_build(dir)?;
            assert_eq!(lock_build(dir).unwrap_err().kind(), ErrorKind::WouldBlock);
            assert_eq!(fs::read_to_string(&path)?, "existing");
            drop(first);
            lock_build(dir)?;
            let error = lock_build(&dir.join("missing")).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::NotFound);
            assert!(error.to_string().contains("package.lock"));
            Ok(())
        })
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn rejects_links_including_dangling_links_and_ordinary_files() -> io::Result<()> {
        temporary(|dir, selection| {
            let out = &selection.out;
            let outside = dir.join("outside");
            fs::create_dir(&outside)?;
            symlink(&outside, out.join("au"))?;
            let rejected = || {
                assert_eq!(
                    selection.preflight().unwrap_err().kind(),
                    ErrorKind::AlreadyExists
                );
            };
            rejected();
            assert_eq!(fs::read_dir(&outside)?.count(), 0);
            fs::remove_file(out.join("au"))?;
            fs::create_dir(out.join("au"))?;
            let bundle = out.join("au/rsSlew4.component");
            symlink(dir.join("missing"), &bundle)?;
            rejected();
            fs::remove_file(&bundle)?;
            fs::create_dir(&bundle)?;
            symlink(&outside, bundle.join("Contents"))?;
            rejected();
            fs::remove_file(bundle.join("Contents"))?;
            fs::create_dir(bundle.join("Contents"))?;
            symlink(dir.join("missing"), bundle.join("Contents/Info.plist"))?;
            rejected();
            fs::remove_dir_all(&bundle)?;
            fs::write(&bundle, "mine")?;
            rejected();
            assert_eq!(fs::read_to_string(&bundle)?, "mine");
            fs::remove_file(bundle)?;
            let zip = out.join(selection.archive_name("vst3"));
            symlink(dir.join("missing"), &zip)?;
            rejected();
            fs::remove_file(&zip)?;
            fs::write(&zip, "mine")?;
            rejected();
            assert_eq!(fs::read_to_string(zip)?, "mine");
            Ok(())
        })
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn checks_all_identities_before_replacing_prior_outputs() -> io::Result<()> {
        temporary(|dir, selection| {
            let out = &selection.out;
            let stage = dir.join("stage");
            let au = "au/rsSlew4.component/Contents";
            let vst = "vst3/rsSlew4.vst3/Contents";
            for (path, format) in [(au, "au"), (vst, "vst3")] {
                fs::create_dir_all(stage.join(path))?;
                fs::create_dir_all(out.join(path))?;
                let xml = format!(
                    "<dict>\n<key>CFBundleIdentifier</key><string>rsAirwindows.Slew4.{format}</string>\n</dict>"
                );
                fs::write(stage.join(path).join("Info.plist"), &xml)?;
                fs::write(out.join(path).join("Info.plist"), xml)?;
            }
            for name in ["LICENSE", "INSTALL.txt", "THIRD_PARTY.txt"] {
                fs::write(stage.join(name), name)?;
            }
            let original = out.join(au).join("previous");
            fs::write(&original, "keep")?;
            let foreign = out.join(vst).join("Info.plist");
            fs::write(
                &foreign,
                "<key>CFBundleIdentifier</key><string>org.other</string>",
            )?;
            assert_eq!(
                selection.publish(&stage).unwrap_err().kind(),
                ErrorKind::AlreadyExists
            );
            assert_eq!(fs::read_to_string(&original)?, "keep");
            assert!(stage.join(au).is_dir());
            fs::copy(stage.join(vst).join("Info.plist"), foreign)?;
            selection.publish(&stage)?;
            assert!(!original.exists());
            archive::check(
                &out.join(selection.archive_name("au")),
                "au",
                "component",
                selection.target,
            )?;
            Ok(())
        })
    }

    #[test]
    fn i686_has_its_own_default_directory_and_archive() -> io::Result<()> {
        let args = Package::parse_from(["package", "clap", "--i686", "PurestGain"]);
        assert_eq!(args.out, Path::new("dist/i686"));
        if cfg!(target_os = "macos") {
            assert!(Selection::resolve(&args).is_err());
            return Ok(());
        }
        let choice = Selection::resolve(&args)?;
        assert!(choice.archive_name("clap").ends_with("-i686.zip"));
        assert_eq!(choice.effects[0].module, "purest_gain");
        let args = Package::parse_from(["package", "clap", "--i686", "--out", "other"]);
        assert_eq!(args.out, Path::new("other"));
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn lv2_catalog_is_a_single_bundle_for_the_selected_architecture() -> io::Result<()> {
        for abi in [vec!["package", "lv2"], vec!["package", "lv2", "--i686"]] {
            let request = Package::parse_from(&abi);
            let selection = Selection::resolve(&request)?;
            assert_eq!(selection.formats, ["lv2"]);
            assert_eq!(selection.effects.len(), CATALOG.len());
            let zip = selection.archive_name("lv2");
            assert!(zip.ends_with(&format!("Linux-{}.zip", request.target().arch())));
            assert!(!zip.contains("selection"));
        }
        let subset = Package::parse_from(["package", "lv2", "Slew4"]);
        assert!(Selection::resolve(&subset).is_err());
        temporary(|_, s| {
            let bundle = s.out.join("rsAirwindows.lv2");
            assert_eq!(
                lv2::preflight(&s.out, s.target)?,
                PathBuf::from("rsAirwindows.lv2")
            );
            fs::create_dir(&bundle)?;
            let marker = bundle.join("user.ttl");
            fs::write(&marker, b"user preset")?;
            assert!(lv2::preflight(&s.out, s.target).is_err());
            assert_eq!(fs::read(marker)?, b"user preset");
            Ok(())
        })
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn lv2_archive_contains_the_library_metadata_and_notices() -> io::Result<()> {
        temporary(|dir, s| {
            let staging = dir.join("stage");
            let bundle = staging.join("lv2/rsAirwindows.lv2");
            fs::create_dir_all(&bundle)?;
            for name in archive::DOCUMENTS {
                fs::write(staging.join(name), name)?;
            }
            for name in ["manifest.ttl", "plugin.ttl", "rsAirwindows.so"] {
                fs::write(bundle.join(name), name)?;
            }
            let output = s.out.join("lv2.zip");
            archive::create(&staging, &output, "lv2")?;
            archive::check(&output, "lv2", "lv2", s.target)?;
            let mut files = zip::ZipArchive::new(fs::File::open(&output)?)?;
            assert_eq!(files.len(), 6);
            let mode = files
                .by_name("lv2/rsAirwindows.lv2/rsAirwindows.so")?
                .unix_mode()
                .unwrap();
            assert_eq!(mode & 0o777, 0o755);
            drop(files);
            fs::write(bundle.join("extra.so"), b"stale")?;
            archive::create(&staging, &output, "lv2")?;
            assert!(archive::check(&output, "lv2", "lv2", s.target).is_err());
            Ok(())
        })
    }

    #[test]
    fn rack_is_one_64_bit_catalog_package() -> io::Result<()> {
        let args = Package::parse_from(["package", "rack", "--out", "out"]);
        let selection = Selection::resolve(&args)?;
        assert_eq!(selection.out, Path::new("out"));
        assert_eq!(selection.formats, ["rack"]);
        assert_eq!(selection.effects.len(), airwindows_catalog::CATALOG.len());
        for flag in ["PurestGain", "--i686"] {
            let request = Package::parse_from(["package", "rack", flag]);
            assert!(Selection::resolve(&request).is_err());
        }
        Ok(())
    }

    #[test]
    fn selection_matches_exact_names_and_fails_closed() {
        let one = Selection::resolve(
            &Package::try_parse_from(["package", "clap", "--out", "build here/", "rsSlew4"])
                .unwrap(),
        )
        .unwrap();
        assert_eq!(one.effects.len(), 1);
        assert_eq!(one.effects[0].module, "slew4");
        assert_eq!(one.formats, ["clap"]);
        assert_eq!(one.out, Path::new("build here"));
        for args in [
            &["all", "slew4"][..],
            &["vst3", "Slew4", "Slew4"],
            &["vst3", "rsSlew4", "Slew4"],
            &["clap", "rsrsSlew4"],
        ] {
            let input = std::iter::once("package").chain(args.iter().copied());
            assert!(Selection::resolve(&Package::try_parse_from(input).unwrap()).is_err());
        }
        let all = Selection::resolve(&Package::try_parse_from(["package"]).unwrap()).unwrap();
        assert_eq!(all.effects.len(), CATALOG.len());
        assert_eq!(all.formats, xtask::NATIVE_FORMATS);
    }
}
