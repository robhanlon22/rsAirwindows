//! Archive a single staged selection without depending on platform zip tools.
use crate::{conflict, existing};
use airwindows_catalog::CATALOG;
use std::{
    collections::HashSet,
    fs::File,
    io::{self, BufReader},
    path::Path,
};
use zip::ZipArchive;

pub(super) const DOCUMENTS: [&str; 3] = ["LICENSE", "THIRD_PARTY.txt", "INSTALL.txt"];

pub(super) fn create(staging: &Path, path: &Path, format: &str) -> io::Result<()> {
    let mut entries = DOCUMENTS.to_vec();
    entries.push(format);
    airwindows_packaging::archive::write(staging, path, "", &entries, |relative| {
        relative.starts_with("vst3") && !cfg!(target_os = "macos")
            || relative == Path::new("lv2/rsAirwindows.lv2/rsAirwindows.so")
            || relative.extension().is_some_and(|ext| ext == "clap")
            || relative.parent().is_some_and(|p| p.ends_with("MacOS"))
    })
}

/// Recognize prior archives by inventory without extracting or executing them.
pub(super) fn check(
    path: &Path,
    format: &str,
    extension: &str,
    target: airwindows_packaging::Target,
) -> io::Result<()> {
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
        || if format == "lv2" {
            names.len() != 3
                || !["manifest.ttl", "plugin.ttl", "rsAirwindows.so"]
                    .iter()
                    .all(|name| names.contains(format!("lv2/rsAirwindows.lv2/{name}").as_str()))
        } else if format == "auv3" {
            ![
                "rsAirwindows.app/Contents/Info.plist",
                "rsAirwindows.app/Contents/PlugIns/rsAirwindowsAUv3.appex/Contents/Info.plist",
            ]
            .iter()
            .all(|name| names.contains(format!("{prefix}{name}").as_str()))
        } else {
            !CATALOG.iter().any(|desc| {
                let name = desc.plugin_name();
                let file = if cfg!(target_os = "macos") {
                    format!("{name}.{extension}/Contents/Info.plist")
                } else if format == "vst3" {
                    let Ok(binary) = target.vst3_path(&name) else {
                        return false;
                    };
                    binary.to_string_lossy().replace('\\', "/")
                } else {
                    format!("{name}.{extension}")
                };
                names.contains(format!("{prefix}{file}").as_str())
            })
        }
    {
        return Err(conflict(path));
    }
    Ok(())
}
