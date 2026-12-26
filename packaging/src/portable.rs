//! Windows and Linux distribute a flat CLAP library and a VST3 module.
//! Only replace the native binary, leaving other architectures untouched.
use crate::{check_directory, conflict, existing};
use airwindows_dsp::Metadata;
use airwindows_packaging::Target;
use std::{
    fs::{self, File},
    io::{self, Error},
    path::{Path, PathBuf},
};

fn relative(target: Target, format: &str, name: &str) -> io::Result<PathBuf> {
    if format == "vst3" {
        target.vst3_path(name)
    } else {
        Ok(format!("{name}.clap").into())
    }
}

pub(super) fn package(
    target: Target,
    _: &Path,
    binary: &Path,
    out: &Path,
    format: &str,
    entry: airwindows_catalog::Entry,
) -> io::Result<()> {
    let desc = entry.metadata;
    let destination = out.join(relative(target, format, &desc.plugin_name())?);
    let data = fs::read(binary)?;
    if !matches_effect(target, &data, format, desc)? {
        return Err(Error::other(format!(
            "unexpected {format} identity or exports in {}",
            binary.display()
        )));
    }
    fs::create_dir_all(destination.parent().expect("native module directory"))?;
    let mut file = File::create_new(destination)?;
    io::Write::write_all(&mut file, &data)?;
    #[cfg(unix)]
    file.set_permissions(fs::metadata(binary)?.permissions())?;
    Ok(())
}

pub(super) fn preflight(
    target: Target,
    directory: &Path,
    format: &str,
    desc: &Metadata,
) -> io::Result<PathBuf> {
    let relative = relative(target, format, &desc.plugin_name())?;
    let mut path = directory.to_path_buf();
    if let Some(parent) = relative.parent() {
        for part in parent {
            path.push(part);
            check_directory(&path)?;
        }
    }
    let path = directory.join(&relative);
    if let Some(kind) = existing(&path)?
        && (!kind.is_file()
            || !matches_effect(target, &fs::read(&path)?, format, desc).unwrap_or(false))
    {
        return Err(conflict(&path));
    }
    Ok(relative)
}

// Never load an existing file to determine whether we own it. Check the
// embedded catalog identity and the complete export table of the PE or ELF.
fn matches_effect(target: Target, data: &[u8], format: &str, desc: &Metadata) -> io::Result<bool> {
    let expected: &[&str] = match format {
        "clap" => &["clap_entry"],
        "vst3" if cfg!(windows) => &["ExitDll", "GetPluginFactory", "InitDll"],
        "vst3" => &["GetPluginFactory", "ModuleEntry", "ModuleExit"],
        _ => return Ok(false),
    };
    target.verify_image(data)?;
    let image = object::File::parse(data).map_err(Error::other)?;
    let names = crate::export_names(&image)?;
    Ok(names == expected
        && [desc.key.as_slice(), desc.name.as_bytes()]
            .into_iter()
            .all(|bytes| data.windows(bytes.len()).any(|window| window == bytes)))
}
