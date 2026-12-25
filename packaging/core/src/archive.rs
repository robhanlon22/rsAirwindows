//! Deterministic selection of release files, with a readback before publication.
use crate::{NOTICES, component, reject_link, vst3_path};
use std::{
    env::consts::{ARCH, OS},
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
    reject_link(dest)?;
    if !prefix.is_empty() {
        component(prefix)?;
    }
    for name in entries {
        component(name)?;
    }
    let dir = dest
        .parent()
        .ok_or_else(|| Error::other("missing archive directory"))?;
    let temporary = tempfile::NamedTempFile::new_in(dir)?;
    let mut archive = ZipWriter::new(BufWriter::new(temporary.as_file()));
    for name in entries {
        append(
            &mut archive,
            root,
            Path::new(prefix),
            Path::new(name),
            &executable,
        )?;
    }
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
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(if executable(relative) { 0o755 } else { 0o644 });
        zip.start_file_from_path(prefix.join(relative), options)?;
        io::copy(&mut File::open(path)?, zip)?;
    } else {
        return Err(Error::other(format!(
            "expected a regular file or directory at {}",
            path.display()
        )));
    }
    Ok(())
}

/// Archive a verified standalone app and its plug-ins. Pass the product's own
/// release number. Only the Linux build of a product with LV2 sets the last flag.
///
/// # Errors
/// Fails on an incomplete product (including the nested AUv3), missing notices,
/// stale installation notes, invalid layout, link, non-executable app or archive error.
pub fn desktop(dist: &Path, name: &str, version: &str, lv2: bool) -> io::Result<PathBuf> {
    component(name)?;
    if version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::other("expected a numeric release number"));
    }
    if lv2 && OS != "linux" {
        return Err(Error::other("LV2 is a Linux bundle"));
    }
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
    let mut entries = vec![app.as_str(), &clap, &vst, "INSTALL.txt"];
    entries.extend(NOTICES);
    let mut required = vec![];
    if OS == "macos" {
        entries.push(&au);
        for item in [&app, &clap, &vst, &au] {
            required.push(PathBuf::from(item).join("Contents/MacOS").join(name));
        }
        let extension =
            PathBuf::from(&app).join(format!("Contents/PlugIns/{name}AUv3.appex/Contents"));
        required.push(extension.join("Info.plist"));
        required.push(extension.join(format!("MacOS/{name}AUv3")));
    } else {
        required.extend([PathBuf::from(&app), PathBuf::from(&clap), vst3_path(name)?]);
    }
    if lv2 {
        entries.push(&bundle);
        let dir = Path::new(&bundle);
        required.push(dir.join(format!("{name}.so")));
        for file in ["manifest.ttl", "plugin.ttl", "presets.ttl"] {
            required.push(dir.join(file));
        }
    }
    for file in &required {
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
        if required.first() == Some(file) {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o111 == 0 {
                return Err(Error::other("standalone app is not executable"));
            }
        }
    }
    let arch = if ARCH == "aarch64" && OS != "linux" {
        "arm64"
    } else {
        ARCH
    };
    let label = format!("{name}-{version}-{OS}-{arch}");
    let path = dist.join(format!("{label}.zip"));
    write(dist, &path, &label, &entries, |p| {
        required.iter().any(|binary| binary == p)
            && !matches!(
                p.extension().and_then(|ext| ext.to_str()),
                Some("plist" | "ttl")
            )
    })?;
    Ok(path)
}
