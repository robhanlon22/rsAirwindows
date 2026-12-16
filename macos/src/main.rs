//! Build and sign isolated `AUv2` and VST3 bundles. No installation step.
#![forbid(unsafe_code)]

mod build;
mod bundle;

use airwindows_catalog::{CATALOG, select};
use airwindows_dsp::Metadata;
use clap::Parser;
use std::collections::HashSet;
use std::fs;
use std::io::{self, Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use xtask::Package;

struct Selection {
    formats: &'static [&'static str],
    out: PathBuf,
    effects: Vec<(&'static Metadata, &'static str)>,
}

impl Selection {
    fn resolve(args: &Package) -> io::Result<Self> {
        let formats = args.formats();
        // A trailing slash can cause lstat to follow the final link.
        let out = args.out.components().collect();
        let effects = select(&args.effects)
            .map_err(|error| Error::other(error.to_string()))?
            .collect();
        Ok(Self {
            formats,
            out,
            effects,
        })
    }

    fn stage(&self, root: &Path, binaries: &build::Artifacts, staging: &Path) -> io::Result<()> {
        for name in ["LICENSE", "THIRD_PARTY.txt", "INSTALL.txt"] {
            fs::copy(root.join(name), staging.join(name))?;
        }
        // Each worker owns a distinct set of bundles. Bound concurrent invocations
        // of Apple's signing tools independently of the number of processors.
        let workers = thread::available_parallelism()?.get().min(8);
        thread::scope(|scope| {
            let tasks: Vec<_> = self
                .effects
                .chunks(self.effects.len().div_ceil(workers))
                .map(|chunk| {
                    scope.spawn(move || -> io::Result<()> {
                        for &(desc, module) in chunk {
                            for &format in self.formats {
                                let binary = binaries.binary(module, format);
                                build::audit(root, &binary, module, format)?;
                                bundle::package(
                                    root,
                                    &binary,
                                    &staging.join(format),
                                    format,
                                    desc,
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
        let arch = match std::env::consts::ARCH {
            "aarch64" => "arm64",
            other => other,
        };
        let subset = if self.effects.len() < CATALOG.len() {
            "-selection"
        } else {
            ""
        };
        format!("rsAirwindows-{format}{subset}-macOS-{arch}.zip")
    }

    fn preflight(&self) -> io::Result<Vec<(&'static str, Vec<String>)>> {
        // Check every selected format before moving even the first bundle.
        check_directory(&self.out)?;
        let mut plans = Vec::new();
        for &format in self.formats {
            let directory = self.out.join(format);
            check_directory(&directory)?;
            let (extension, namespace) = match format {
                "au" => ("component", "audiounit"),
                "vst3" => ("vst3", "vst3"),
                _ => {
                    return Err(Error::other(format!(
                        "unsupported bundle format {format:?}"
                    )));
                }
            };
            let mut names = Vec::with_capacity(self.effects.len());
            for &(desc, _) in &self.effects {
                let name = format!("{}.{extension}", desc.plugin_name());
                let identifier = format!("rs.com.airwindows.{namespace}.{}", desc.name);
                check_bundle(&directory.join(&name), &identifier)?;
                names.push(name);
            }
            check_archive(&self.out.join(self.archive_name(format)), format, extension)?;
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
            let status = Command::new("/usr/bin/zip")
                .current_dir(staging)
                .args([
                    "-q",
                    "-X",
                    "-r",
                    &file,
                    format,
                    "LICENSE",
                    "THIRD_PARTY.txt",
                    "INSTALL.txt",
                ])
                .status()?;
            if !status.success()
                || !Command::new("/usr/bin/unzip")
                    .arg("-tq")
                    .arg(&zip)
                    .status()?
                    .success()
            {
                return Err(Error::other(format!(
                    "archive verification failed for {file}"
                )));
            }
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
                "{} standalone {format} plug-ins in {}",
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
    if !check_directory(current)? {
        return fs::rename(staged, current);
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

fn check_bundle(path: &Path, identifier: &str) -> io::Result<()> {
    if !check_directory(path)? {
        return Ok(());
    }
    let contents = path.join("Contents");
    let plist = contents.join("Info.plist");
    if !check_directory(&contents)? || !existing(&plist)?.is_some_and(|f| f.is_file()) {
        return Err(conflict(path));
    }
    // Recognize only the XML layout produced by bundle::package. A foreign
    // or unrecognized plist must never authorize replacing an entire folder.
    let xml = fs::read_to_string(&plist)?;
    let key = "<key>CFBundleIdentifier</key>";
    let expected = format!("{key}<string>{identifier}</string>");
    if xml.contains("<!--")
        || xml.matches(key).count() != 1
        || !xml.lines().any(|line| line.trim() == expected)
    {
        return Err(conflict(path));
    }
    Ok(())
}

fn check_archive(path: &Path, format: &str, extension: &str) -> io::Result<()> {
    let Some(kind) = existing(path)? else {
        return Ok(());
    };
    if !kind.is_file() {
        return Err(conflict(path));
    }
    // A previous selection may contain other effects. Check its inventory
    // without extracting anything or trusting an arbitrary file named .zip.
    let listing = Command::new("/usr/bin/unzip")
        .arg("-Z1")
        .arg(path)
        .output()?;
    let text = std::str::from_utf8(&listing.stdout).map_err(|_| conflict(path))?;
    let mut names: HashSet<_> = text.lines().collect();
    let prefix = format!("{format}/");
    if !listing.status.success()
        || !["LICENSE", "INSTALL.txt", "THIRD_PARTY.txt"]
            .iter()
            .all(|name| names.remove(name))
        || names
            .iter()
            .any(|name| !name.starts_with(&prefix) || name.contains("/../"))
        || !CATALOG.iter().any(|desc| {
            names.contains(
                format!(
                    "{prefix}{}.{extension}/Contents/Info.plist",
                    desc.plugin_name()
                )
                .as_str(),
            )
        })
    {
        return Err(conflict(path));
    }
    Ok(())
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
    let modules: Vec<_> = selection
        .effects
        .iter()
        .map(|(_, module)| *module)
        .collect();
    let binaries = build::compile(&root, &work, &modules, selection.formats)?;
    fs::create_dir_all(&selection.out)?;
    with_staging(&selection.out, |staging| {
        selection.stage(&root, &binaries, staging)?;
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
        let mut selection =
            Selection::resolve(&Package::try_parse_from(["package", "both", "Slew4"]).unwrap())?;
        selection.out = dir.join("output");
        fs::create_dir(&selection.out)?;
        let result = test(&dir, &selection);
        fs::remove_dir_all(dir)?;
        result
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

    #[test]
    fn checks_all_identities_before_replacing_prior_outputs() -> io::Result<()> {
        temporary(|dir, selection| {
            let out = &selection.out;
            let stage = dir.join("stage");
            let au = "au/rsSlew4.component/Contents";
            let vst = "vst3/rsSlew4.vst3/Contents";
            for (path, namespace) in [(au, "audiounit"), (vst, "vst3")] {
                fs::create_dir_all(stage.join(path))?;
                fs::create_dir_all(out.join(path))?;
                let xml = format!(
                    "<dict>\n<key>CFBundleIdentifier</key><string>rs.com.airwindows.{namespace}.Slew4</string>\n</dict>"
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
            check_archive(&out.join(selection.archive_name("au")), "au", "component")?;
            Ok(())
        })
    }

    #[test]
    fn selection_matches_exact_names_and_fails_closed() {
        let one = Selection::resolve(
            &Package::try_parse_from(["package", "au", "--out", "build here/", "rsSlew4"]).unwrap(),
        )
        .unwrap();
        assert_eq!(one.effects.len(), 1);
        assert_eq!(one.effects[0].1, "slew4");
        assert_eq!(one.formats, ["au"]);
        assert_eq!(one.out, Path::new("build here"));
        for args in [
            &["both", "slew4"][..],
            &["vst3", "Slew4", "Slew4"],
            &["vst3", "rsSlew4", "Slew4"],
            &["au", "rsrsSlew4"],
        ] {
            let input = std::iter::once("package").chain(args.iter().copied());
            assert!(Selection::resolve(&Package::try_parse_from(input).unwrap()).is_err());
        }
        let all = Selection::resolve(&Package::try_parse_from(["package"]).unwrap()).unwrap();
        assert_eq!(all.effects.len(), CATALOG.len());
        assert_eq!(all.formats, ["au", "vst3"]);
    }
}
