//! Windows and Linux distribute a flat CLAP library and a VST3 module.
//! Only replace the native binary, leaving other architectures untouched.
use crate::{check_directory, conflict, existing};
use airwindows_catalog::vst3_binary;
use airwindows_dsp::Metadata;
use object::{NameOrOrdinal, Object};
use std::{
    fs::{self, File},
    io::{self, Error},
    path::{Path, PathBuf},
};

fn relative(format: &str, name: &str) -> PathBuf {
    if format == "vst3" {
        vst3_binary(name)
    } else {
        format!("{name}.clap").into()
    }
}

pub(super) fn package(
    _: &Path,
    binary: &Path,
    out: &Path,
    format: &str,
    desc: &Metadata,
) -> io::Result<()> {
    let destination = out.join(relative(format, &desc.plugin_name()));
    let data = fs::read(binary)?;
    if !matches_effect(&data, format, desc)? {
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

pub(super) fn preflight(directory: &Path, format: &str, desc: &Metadata) -> io::Result<PathBuf> {
    let relative = relative(format, &desc.plugin_name());
    let mut path = directory.to_path_buf();
    if let Some(parent) = relative.parent() {
        for part in parent {
            path.push(part);
            check_directory(&path)?;
        }
    }
    let path = directory.join(&relative);
    if let Some(kind) = existing(&path)?
        && (!kind.is_file() || !matches_effect(&fs::read(&path)?, format, desc).unwrap_or(false))
    {
        return Err(conflict(&path));
    }
    Ok(relative)
}

// Never load an existing file to determine whether we own it. Check the
// embedded catalog identity and the complete export table of the PE or ELF.
fn matches_effect(data: &[u8], format: &str, desc: &Metadata) -> io::Result<bool> {
    let expected: &[&str] = match format {
        "clap" => &["clap_entry"],
        "vst3" if cfg!(windows) => &["ExitDll", "GetPluginFactory", "InitDll"],
        "vst3" => &["GetPluginFactory", "ModuleEntry", "ModuleExit"],
        _ => return Ok(false),
    };
    let image = object::File::parse(data).map_err(Error::other)?;
    let mut names = Vec::new();
    for export in image.exports().map_err(Error::other)? {
        let export = export.map_err(Error::other)?;
        let NameOrOrdinal::Name(name) = export.name() else {
            return Ok(false);
        };
        names.push(std::str::from_utf8(name).map_err(Error::other)?.to_owned());
    }
    names.sort_unstable();
    Ok(names == expected
        && [desc.id, desc.name].into_iter().all(|text| {
            data.windows(text.len())
                .any(|window| window == text.as_bytes())
        }))
}
