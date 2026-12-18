//! Package one standalone macOS plug-in into a fresh staging directory.
#![forbid(unsafe_code)]

use crate::{check_directory, conflict, existing};
use airwindows_dsp::{Metadata, VENDOR};
use std::fs;
use std::io::{self, Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn preflight(directory: &Path, format: &str, desc: &Metadata) -> io::Result<PathBuf> {
    let (extension, namespace) = if format == "au" {
        ("component", "audiounit")
    } else {
        (format, format)
    };
    let name = format!("{}.{extension}", desc.plugin_name());
    let identifier = format!("rs.com.airwindows.{namespace}.{}", desc.name);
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
    desc: &Metadata,
) -> io::Result<()> {
    let name = desc.name;
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("invalid effect name for a macOS bundle identifier: {name:?}"),
        ));
    }
    let executable = desc.plugin_name();
    let (extension, namespace, component) = match format {
        "au" => ("component", "audiounit", au_entry(desc, &executable)?),
        "vst3" | "clap" => (format, format, String::new()),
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
    let identifier = format!("rs.com.airwindows.{namespace}.{name}");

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
    check_exports(&staged, format)?;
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

fn check_exports(binary: &Path, format: &str) -> io::Result<()> {
    let output = Command::new("/usr/bin/nm")
        .arg("-gjU")
        .arg(binary)
        .output()?;
    if !output.status.success() {
        return Err(Error::other(format!(
            "could not inspect {}: {}",
            binary.display(),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let symbols = String::from_utf8(output.stdout).map_err(Error::other)?;
    if !expected_exports(&symbols, format) {
        return Err(Error::other(format!(
            "unexpected {format} exports from {}: {symbols:?}",
            binary.display()
        )));
    }
    Ok(())
}

fn expected_exports(symbols: &str, format: &str) -> bool {
    let mut names: Vec<_> = symbols.lines().collect();
    names.sort_unstable();
    match format {
        "au" => names == ["_rsAirwindowsFactory"],
        "clap" => names == ["_clap_entry"],
        "vst3" => names == ["_GetPluginFactory", "_bundleEntry", "_bundleExit"],
        _ => false,
    }
}

fn au_entry(desc: &Metadata, name: &str) -> io::Result<String> {
    let subtype = desc
        .id
        .strip_prefix("rs")
        .filter(|s| s.len() == 4 && s.bytes().all(|b| (32..=126).contains(&b)))
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                format!("invalid AU identifier {:?} for {}", desc.id, desc.name),
            )
        })?;
    // Printable FourCCs may include XML metacharacters.
    let subtype = subtype
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    Ok(format!(
        r"    <key>AudioComponents</key>
    <array>
        <dict>
            <key>type</key><string>aufx</string>
            <key>manufacturer</key><string>rsAw</string>
            <key>subtype</key><string>{subtype}</string>
            <key>name</key><string>{VENDOR}: {name}</string>
            <key>version</key><integer>256</integer>
            <key>factoryFunction</key><string>rsAirwindowsFactory</string>
            <key>sandboxSafe</key><true/>
            <key>tags</key><array><string>Effects</string></array>
        </dict>
    </array>
"
    ))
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
    <key>CFBundleVersion</key><string>1</string>
{component}</dict>
</plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::expected_exports;

    #[test]
    fn only_the_selected_formats_entry_points_are_exported() {
        let au = "_rsAirwindowsFactory\n";
        let vst = "_bundleEntry\n_bundleExit\n_GetPluginFactory\n";
        assert!(expected_exports(au, "au"));
        assert!(expected_exports(vst, "vst3"));
        assert!(expected_exports("_clap_entry\n", "clap"));
        for format in ["au", "vst3", "clap"] {
            assert!(!expected_exports(&format!("{vst}_clap_entry\n"), format));
            assert!(!expected_exports("", format));
            assert!(!expected_exports(&format!("{au}{vst}"), format));
        }
        assert!(!expected_exports(
            "_GetPluginFactory\n_bundleEntry\n",
            "vst3"
        ));
        assert!(!expected_exports(&au.repeat(2), "au"));
    }
}
