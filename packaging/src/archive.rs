//! Archive a single staged selection without depending on platform zip tools.
use crate::{conflict, existing};
use airwindows_catalog::CATALOG;
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, BufReader, BufWriter},
    path::Path,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

pub(super) const DOCUMENTS: [&str; 3] = ["LICENSE", "THIRD_PARTY.txt", "INSTALL.txt"];

pub(super) fn create(staging: &Path, path: &Path, format: &str) -> io::Result<()> {
    let file = File::create(path)?;
    let mut archive = ZipWriter::new(BufWriter::new(file));
    for name in DOCUMENTS.into_iter().chain([format]) {
        append(&mut archive, staging, Path::new(name))?;
    }
    let mut output = archive.finish()?;
    io::Write::flush(&mut output)?;
    drop(output);
    // Reading every member through EOF also checks its CRC.
    let mut archive = ZipArchive::new(BufReader::new(File::open(path)?))?;
    for index in 0..archive.len() {
        io::copy(&mut archive.by_index(index)?, &mut io::sink())?;
    }
    Ok(())
}

fn append(
    archive: &mut ZipWriter<BufWriter<File>>,
    root: &Path,
    relative: &Path,
) -> io::Result<()> {
    let path = root.join(relative);
    let kind = fs::symlink_metadata(&path)?.file_type();
    if kind.is_dir() {
        let mut names = fs::read_dir(path)?
            .map(|entry| entry.map(|e| e.file_name()))
            .collect::<io::Result<Vec<_>>>()?;
        names.sort_unstable();
        for name in names {
            append(archive, root, &relative.join(name))?;
        }
    } else if kind.is_file() {
        let executable = relative.starts_with("vst3") && !cfg!(target_os = "macos")
            || relative.extension().is_some_and(|ext| ext == "clap")
            || relative.parent().is_some_and(|p| p.ends_with("MacOS"));
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(if executable { 0o755 } else { 0o644 });
        archive.start_file_from_path(relative, options)?;
        io::copy(&mut File::open(path)?, archive)?;
    } else {
        return Err(conflict(&path));
    }
    Ok(())
}

/// Recognize prior archives by inventory without extracting or executing them.
pub(super) fn check(path: &Path, format: &str, extension: &str) -> io::Result<()> {
    let Some(kind) = existing(path)? else {
        return Ok(());
    };
    if !kind.is_file() {
        return Err(conflict(path));
    }
    let archive = ZipArchive::new(BufReader::new(File::open(path)?)).map_err(|_| conflict(path))?;
    let mut names = archive
        .file_names()
        .collect::<zip::result::ZipResult<HashSet<_>>>()
        .map_err(|_| conflict(path))?;
    let prefix = format!("{format}/");
    if names.len() != archive.len()
        || !DOCUMENTS.iter().all(|name| names.remove(*name))
        || names
            .iter()
            .any(|name| !name.starts_with(&prefix) || name.contains("/../") || name.contains('\\'))
        || !CATALOG.iter().any(|desc| {
            let name = desc.plugin_name();
            let file = if cfg!(target_os = "macos") {
                format!("{name}.{extension}/Contents/Info.plist")
            } else if format == "vst3" {
                airwindows_catalog::vst3_binary(&name)
                    .to_string_lossy()
                    .replace('\\', "/")
            } else {
                format!("{name}.{extension}")
            };
            names.contains(format!("{prefix}{file}").as_str())
        })
    {
        return Err(conflict(path));
    }
    Ok(())
}
