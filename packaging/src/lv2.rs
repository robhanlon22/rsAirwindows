//! Stage exactly one catalog bundle. A rerun must leave unrelated directories
//! and other architectures alone, even if they have the expected name.
use crate::{check_directory, conflict, existing, export_names};
use airwindows_packaging::{Target, lv2};
use std::{
    fs,
    io::{self, Error},
    path::{Path, PathBuf},
};

const BUNDLE: &str = "rsAirwindows.lv2";
const MODULE: &str = "rsAirwindows.so";

pub(super) fn stage(root: &Path, out: &Path, abi: Target) -> io::Result<()> {
    let (mut build, dir) = airwindows_package::catalog(root, abi, "lv2", "build")?;
    if !build
        .args(["--lib", "--bin", "lv2_manifest"])
        .status()?
        .success()
    {
        return Err(Error::other("LV2 build failed"));
    }
    lv2::stage(&dir.join("libairwindows_lv2.so"), out, abi, "rsAirwindows")?;
    preflight(out, abi)?;
    Ok(())
}

pub(super) fn preflight(directory: &Path, abi: Target) -> io::Result<PathBuf> {
    let bundle = directory.join(BUNDLE);
    if check_directory(&bundle)? && !owned(&bundle, abi).unwrap_or(false) {
        return Err(conflict(&bundle));
    }
    Ok(BUNDLE.into())
}

fn owned(bundle: &Path, abi: Target) -> io::Result<bool> {
    if fs::read_dir(bundle)?.count() != 3 {
        return Ok(false);
    }
    for name in [MODULE, "manifest.ttl", "plugin.ttl"] {
        if existing(&bundle.join(name))?.is_none_or(|kind| !kind.is_file()) {
            return Ok(false);
        }
    }
    let data = fs::read(bundle.join(MODULE))?;
    abi.verify_image(&data)?;
    let image = object::File::parse(&*data).map_err(Error::other)?;
    let prefix = "https://github.com/robhanlon22/rsAirwindows#";
    Ok(
        export_names(&image)? == ["lv2_descriptor", "lv2ui_descriptor"]
            && data.windows(prefix.len()).any(|w| w == prefix.as_bytes())
            && ["manifest.ttl", "plugin.ttl"].iter().all(|name| {
                fs::read_to_string(bundle.join(name)).is_ok_and(|text| text.contains(prefix))
            }),
    )
}
