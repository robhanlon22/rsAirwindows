//! Deterministic selection of release files, with a readback before publication.
use crate::{NOTICES, Target, component, reject_link};
use std::{
    env::consts::OS,
    fs::{self, File},
    io::{self, BufReader, BufWriter, Error, Write},
    path::{Path, PathBuf},
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

/// Compress the named direct children of a staging directory in caller order.
/// Subdirectories are sorted. An empty prefix places files at the ZIP root.
/// The permission predicate receives a path relative to the staging directory.
///
/// # Errors
/// Rejects links, special files, invalid names and unreadable members. The old
/// destination survives a failed write or CRC check.
pub fn write(
    root: &Path,
    dest: &Path,
    prefix: &str,
    entries: &[&str],
    executable: impl Fn(&Path) -> bool,
) -> io::Result<()> {
    reject_link(root)?;
    if !prefix.is_empty() {
        component(prefix)?;
    }
    for name in entries {
        component(name)?;
    }
    publish(dest, |archive| {
        for name in entries {
            append(
                archive,
                root,
                Path::new(prefix),
                Path::new(name),
                &executable,
            )?;
        }
        Ok(())
    })
}

fn publish(
    dest: &Path,
    build: impl FnOnce(&mut ZipWriter<BufWriter<&File>>) -> io::Result<()>,
) -> io::Result<()> {
    reject_link(dest)?;
    let dir = dest
        .parent()
        .ok_or_else(|| Error::other("missing archive directory"))?;
    let temporary = tempfile::NamedTempFile::new_in(dir)?;
    let mut archive = ZipWriter::new(BufWriter::new(temporary.as_file()));
    build(&mut archive)?;
    let mut output = archive.finish()?;
    output.flush()?;
    drop(output);
    // Reading every member through EOF checks its CRC before replacing a prior release.
    let mut check = ZipArchive::new(BufReader::new(temporary.reopen()?))?;
    for i in 0..check.len() {
        io::copy(&mut check.by_index(i)?, &mut io::sink())?;
    }
    drop(check);
    temporary.persist(dest).map_err(|e| e.error)?;
    Ok(())
}

fn append(
    zip: &mut ZipWriter<BufWriter<&File>>,
    root: &Path,
    prefix: &Path,
    relative: &Path,
    executable: &impl Fn(&Path) -> bool,
) -> io::Result<()> {
    let path = root.join(relative);
    let kind = fs::symlink_metadata(&path)?.file_type();
    if kind.is_dir() {
        let mut names = fs::read_dir(path)?
            .map(|entry| entry.map(|e| e.file_name()))
            .collect::<io::Result<Vec<_>>>()?;
        names.sort_unstable();
        for name in names {
            component(
                name.to_str()
                    .ok_or_else(|| Error::other("non-UTF-8 archive path"))?,
            )?;
            append(zip, root, prefix, &relative.join(name), executable)?;
        }
    } else if kind.is_file() {
        if relative.ends_with(".DS_Store") {
            return Ok(());
        }
        append_file(zip, &path, &prefix.join(relative), executable(relative))?;
    } else {
        return Err(Error::other(format!(
            "expected a regular file or directory at {}",
            path.display()
        )));
    }
    Ok(())
}

fn append_file(
    zip: &mut ZipWriter<BufWriter<&File>>,
    source: &Path,
    member: &Path,
    executable: bool,
) -> io::Result<()> {
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(if executable { 0o755 } else { 0o644 });
    zip.start_file_from_path(member, options)?;
    io::copy(&mut File::open(source)?, zip)?;
    Ok(())
}

/// Archive the product's plug-ins and, for a 64-bit build, the standalone app.
/// Linux always includes LV2. Set `lv2_presets` to include a required presets file.
/// Windows and Linux use the exact file list for the selected architecture.
/// macOS includes the resources and signatures of the selected bundles.
///
/// # Errors
/// Fails on incomplete products, mismatched builds, links or archive errors.
pub fn desktop(
    dist: &Path,
    name: &str,
    version: &str,
    target: Target,
    lv2_presets: bool,
) -> io::Result<PathBuf> {
    component(name)?;
    if version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::other("expected a numeric release number"));
    }
    target.triple()?;
    reject_link(dist)?;
    let install = dist.join("INSTALL.txt");
    let heading = format!("{name} {version}");
    if !fs::symlink_metadata(&install)?.is_file()
        || fs::read_to_string(&install)?.lines().next() != Some(heading.as_str())
    {
        return Err(Error::other(format!(
            "{} must start with {heading:?}",
            install.display()
        )));
    }
    let app = format!(
        "{name}{}",
        match OS {
            "macos" => ".app",
            "windows" => ".exe",
            _ => "",
        }
    );
    let clap = format!("{name}.clap");
    let vst = format!("{name}.vst3");
    let au = format!("{name}.component");
    let bundle = format!("{name}.lv2");
    let mut binaries = Vec::new();
    let mut documents = vec![PathBuf::from("INSTALL.txt")];
    documents.extend(NOTICES.map(PathBuf::from));
    if OS == "macos" {
        for item in [&app, &clap, &vst, &au] {
            binaries.push(PathBuf::from(item).join("Contents/MacOS").join(name));
        }
        let extension =
            PathBuf::from(&app).join(format!("Contents/PlugIns/{name}AUv3.appex/Contents"));
        documents.push(extension.join("Info.plist"));
        binaries.push(extension.join(format!("MacOS/{name}AUv3")));
    } else {
        if !target.is_i686() {
            binaries.push(PathBuf::from(&app));
        }
        binaries.extend([PathBuf::from(&clap), target.vst3_path(name)?]);
    }
    if OS == "linux" {
        let dir = Path::new(&bundle);
        binaries.push(dir.join(format!("{name}.so")));
        documents.extend([dir.join("manifest.ttl"), dir.join("plugin.ttl")]);
        if lv2_presets {
            documents.push(dir.join("presets.ttl"));
        }
    }
    for file in binaries.iter().chain(&documents) {
        // Checking only the last component would still follow a symlink
        // at Contents, the architecture directory or the bundle itself.
        for parent in file.ancestors().skip(1) {
            reject_link(&dist.join(parent))?;
        }
        let path = dist.join(file);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))?;
        if !metadata.is_file() || metadata.len() == 0 {
            return Err(Error::other(format!(
                "missing or empty artifact {}",
                path.display()
            )));
        }
        #[cfg(unix)]
        if !target.is_i686() && binaries.first() == Some(file) {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o111 == 0 {
                return Err(Error::other("standalone app is not executable"));
            }
        }
    }
    for file in &binaries {
        target.verify_binary(&dist.join(file))?;
    }
    let label = format!("{name}-{version}-{OS}-{}", target.arch());
    let path = dist.join(format!("{label}.zip"));
    if OS == "macos" {
        let mut entries = vec![app.as_str(), &clap, &vst, &au, "INSTALL.txt"];
        entries.extend(NOTICES);
        write(dist, &path, &label, &entries, |p| {
            binaries.iter().any(|b| b == p)
        })?;
    } else {
        // Desktop products share a persistent staging directory. Never walk
        // an entire VST3 or LV2 directory into a single-architecture ZIP.
        publish(&path, |archive| {
            for file in binaries.iter().chain(&documents) {
                append_file(
                    archive,
                    &dist.join(file),
                    &Path::new(&label).join(file),
                    binaries.contains(file),
                )?;
            }
            Ok(())
        })?;
    }
    Ok(path)
}
