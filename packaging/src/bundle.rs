//! Package one standalone macOS plug-in into a fresh staging directory.
#![forbid(unsafe_code)]

use crate::{check_directory, conflict, existing};
use airwindows_dsp::{Metadata, VENDOR};
use object::read::macho::MachOFile64;
use std::fs;
use std::io::{self, Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn preflight(directory: &Path, format: &str, desc: &Metadata) -> io::Result<PathBuf> {
    let extension = if format == "au" { "component" } else { format };
    let name = format!("{}.{extension}", desc.plugin_name());
    let identifier = format!("{}.{format}", desc.id());
    check_bundle(&directory.join(&name), &identifier)?;
    Ok(name.into())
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

/// Only the staged executable is modified. Keep the original dylib for
/// symbol inspection and validation.
pub(super) fn package(
    root: &Path,
    binary: &Path,
    out: &Path,
    format: &str,
    entry: airwindows_catalog::Entry,
) -> io::Result<()> {
    let desc = entry.metadata;
    let executable = desc.plugin_name();
    let (extension, component) = match format {
        "au" => ("component", au_entry(desc, &executable)),
        "vst3" | "clap" => (format, String::new()),
        _ => {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("unknown plug-in format {format:?}, expected au, vst3 or clap"),
            ));
        }
    };
    let bundle_name = format!("{executable}.{extension}");
    let bundle = out.join(&bundle_name);
    let contents = bundle.join("Contents");
    let staged = contents.join("MacOS").join(&executable);
    let resources = contents.join("Resources");
    let plist = contents.join("Info.plist");
    let identifier = format!("{}.{format}", desc.id());

    at(out, fs::create_dir_all(out))?;
    // An existing directory indicates a duplicate job or a name collision.
    // Never overwrite another worker's executable or invalidate its signature.
    at(&bundle, fs::create_dir(&bundle))?;
    at(&contents, fs::create_dir_all(contents.join("MacOS")))?;
    at(&resources, fs::create_dir(&resources))?;
    copy(binary, &staged)?;
    copy(&root.join("LICENSE"), &resources.join("LICENSE"))?;
    let xml = manifest(&executable, &identifier, &component);
    at(&plist, fs::write(&plist, xml))?;
    run(Command::new("/usr/bin/plutil").arg("-lint").arg(&plist))?;

    let install_name = format!("@rpath/{bundle_name}/Contents/MacOS/{executable}");
    run(Command::new("/usr/bin/install_name_tool")
        .arg("-id")
        .arg(install_name)
        .arg(&staged))?;
    run(Command::new("/usr/bin/strip").arg("-x").arg(&staged))?;
    at(
        &staged,
        check_binary(&fs::read(&staged)?, format, entry.has_editor()),
    )?;
    run(Command::new("/usr/bin/codesign")
        .args(["--force", "--sign", "-", "--timestamp=none"])
        .arg(&bundle))?;
    run(Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict"])
        .arg(&bundle))
}

fn at<T>(path: &Path, result: io::Result<T>) -> io::Result<T> {
    result.map_err(|error| Error::new(error.kind(), format!("{}: {error}", path.display())))
}

fn copy(source: &Path, destination: &Path) -> io::Result<()> {
    fs::copy(source, destination).map_err(|error| {
        Error::new(
            error.kind(),
            format!(
                "copy {} to {}: {error}",
                source.display(),
                destination.display()
            ),
        )
    })?;
    Ok(())
}

// Keep successful parallel jobs quiet. Include both output streams on error
// because plutil and the signing tools report failures on different streams.
fn run(command: &mut Command) -> io::Result<()> {
    let output = command
        .output()
        .map_err(|error| Error::new(error.kind(), format!("could not run {command:?}: {error}")))?;
    if !output.status.success() {
        return Err(Error::other(format!(
            "{command:?} failed ({})\n{}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout).trim(),
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(())
}

fn check_binary(data: &[u8], format: &str, editor: bool) -> io::Result<()> {
    let image = MachOFile64::parse(data).map_err(Error::other)?;
    check_string_table(&image)?;
    let mut names = crate::export_names(&image)?;
    // objc2 emits these four versioned data symbols for the Metal backend's
    // DisplayLinkTarget. Only GPUI bundles may have them. Keep the format
    // entry-point check exact, including for the other 555 plug-ins.
    if editor {
        check_metal_exports(&mut names)?;
    }
    if !expected_exports(&names, format) {
        return Err(Error::other(format!(
            "unexpected {format} exports: {names:?}"
        )));
    }
    Ok(())
}

// A valid signature alone doesn't imply that dyld can load the image.
// On macOS 27 a 64-bit Mach-O string pool must be 8-byte aligned.
fn check_string_table(image: &MachOFile64<'_>) -> io::Result<()> {
    let mut commands = image.macho_load_commands().map_err(Error::other)?;
    while let Some(command) = commands.next().map_err(Error::other)? {
        if let Some(table) = command.symtab().map_err(Error::other)? {
            let offset = table.stroff.get(image.endian());
            if !offset.is_multiple_of(8) {
                return Err(Error::other(format!(
                    "misaligned Mach-O string pool at {offset:#x}"
                )));
            }
            return Ok(());
        }
    }
    Err(Error::other("missing Mach-O symbol table"))
}

fn check_metal_exports(names: &mut Vec<String>) -> io::Result<()> {
    for prefix in ["CLASS", "DROP_FLAG_OFFSET", "IVAR_OFFSET", "REGISTER_CLASS"] {
        let name = format!("___{prefix}_gpui_platform_apple::display_link::DisplayLinkTarget0.3.0");
        let index = names
            .binary_search(&name)
            .map_err(|_| Error::other(format!("missing GPUI metadata: {name}")))?;
        names.remove(index);
    }
    Ok(())
}

fn expected_exports(names: &[String], format: &str) -> bool {
    match format {
        "au" => names == ["_rsAirwindowsFactory"],
        "clap" => names == ["_clap_entry"],
        "vst3" => names == ["_GetPluginFactory", "_bundleEntry", "_bundleExit"],
        _ => false,
    }
}

fn au_entry(desc: &Metadata, name: &str) -> String {
    let version = Metadata::AU_VERSION;
    let subtype = desc
        .au_subtype()
        .map(char::from)
        .into_iter()
        .collect::<String>();
    format!(
        r"    <key>AudioComponents</key>
    <array>
        <dict>
            <key>type</key><string>aufx</string>
            <key>manufacturer</key><string>rsAw</string>
            <key>subtype</key><string>{subtype}</string>
            <key>name</key><string>{VENDOR}: {name}</string>
            <key>version</key><integer>{version}</integer>
            <key>factoryFunction</key><string>rsAirwindowsFactory</string>
            <key>sandboxSafe</key><true/>
            <key>tags</key><array><string>Effects</string></array>
        </dict>
    </array>
"
    )
}

fn manifest(executable: &str, identifier: &str, component: &str) -> String {
    let version = env!("CARGO_PKG_VERSION");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleName</key><string>{executable}</string>
    <key>CFBundleExecutable</key><string>{executable}</string>
    <key>CFBundleIdentifier</key><string>{identifier}</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundlePackageType</key><string>BNDL</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>10</string>
{component}</dict>
</plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::{MachOFile64, Metadata, au_entry, check_string_table, expected_exports, manifest};
    use object::macho::{CPU_TYPE_ARM64, LC_SYMTAB, MH_DYLIB, MH_MAGIC_64};

    #[test]
    fn mac_bundles_and_the_installation_guide_agree_on_the_release() {
        let desc = Metadata::stereo("PurestGain", &[]);
        let au = au_entry(&desc, "rsPurestGain");
        let [hi, lo, minor, patch] = Metadata::AU_VERSION.to_be_bytes();
        let major = u16::from_be_bytes([hi, lo]);
        // Advance the Mac build number on every release, including patches.
        let (release, build) = ("0.10.0", "10");
        assert_eq!(release, env!("CARGO_PKG_VERSION"));
        assert_eq!(release, format!("{major}.{minor}.{patch}"));
        assert!(au.contains(&format!(
            "<key>version</key><integer>{}</integer>",
            Metadata::AU_VERSION
        )));
        let plist = manifest("rsPurestGain", "rsAirwindows.PurestGain.au", &au);
        assert!(plist.contains(&format!(
            "<key>CFBundleShortVersionString</key><string>{release}</string>"
        )));
        assert!(plist.contains(&format!(
            "<key>CFBundleVersion</key><string>{build}</string>"
        )));
        assert!(
            include_str!("../../INSTALL.txt").starts_with(&format!("rsAirwindows {release}\n"))
        );
    }

    #[test]
    fn the_linkedit_string_pool_must_start_on_an_eight_byte_boundary() {
        for offset in [56, 60] {
            // One LC_SYMTAB, no symbols, one NUL byte in the string pool.
            let image = [
                MH_MAGIC_64,
                CPU_TYPE_ARM64.0,
                0,
                MH_DYLIB.0,
                1,
                24,
                0,
                0,
                LC_SYMTAB.0,
                24,
                56,
                0,
                offset,
                1,
                0,
                0,
            ]
            .map(u32::to_le_bytes);
            let file = MachOFile64::parse(image.as_flattened()).expect("valid Mach-O");
            assert_eq!(check_string_table(&file).is_ok(), offset == 56);
        }
    }

    #[test]
    fn a_metal_editor_has_exactly_four_known_metadata_exports() {
        let mut names = vec!["_clap_entry".to_owned()];
        names.extend(
            ["CLASS", "DROP_FLAG_OFFSET", "IVAR_OFFSET", "REGISTER_CLASS"].map(|part| {
                format!("___{part}_gpui_platform_apple::display_link::DisplayLinkTarget0.3.0")
            }),
        );
        names.sort();
        assert!(!expected_exports(&names, "clap"));
        let mut bad = names.clone();
        bad.remove(0);
        assert!(super::check_metal_exports(&mut bad).is_err());
        super::check_metal_exports(&mut names).expect("expected class metadata");
        assert!(expected_exports(&names, "clap"));
    }

    #[test]
    fn only_the_selected_formats_entry_points_are_exported() {
        let au = ["_rsAirwindowsFactory".to_owned()];
        let clap = ["_clap_entry".to_owned()];
        let vst = ["_GetPluginFactory", "_bundleEntry", "_bundleExit"].map(str::to_owned);
        assert!(expected_exports(&au, "au"));
        assert!(expected_exports(&clap, "clap"));
        assert!(expected_exports(&vst, "vst3"));
        for format in ["au", "vst3", "clap"] {
            assert!(!expected_exports(&[vst.as_slice(), &clap].concat(), format));
            assert!(!expected_exports(&[], format));
            assert!(!expected_exports(&[au.as_slice(), &vst].concat(), format));
        }
        assert!(!expected_exports(&vst[..2], "vst3"));
        assert!(!expected_exports(&[au.as_slice(), &au].concat(), "au"));
    }
}
