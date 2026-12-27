//! Apple bundle metadata and local ad-hoc signing.
use std::{
    io::{self, Error},
    path::Path,
    process::Command,
};
#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
mod icon;
#[cfg(feature = "desktop")]
pub use desktop::{App, Desktop};
#[cfg(feature = "desktop")]
pub use icon::{Artwork, Icon};

fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Build a property list from the caller's version and identifier.
/// The final argument contains trusted XML for the product and format.
pub fn manifest(
    executable: &str,
    identifier: &str,
    kind: &str,
    version: &str,
    build: &str,
    extra: &str,
) -> String {
    let [executable, identifier, kind, version, build] =
        [executable, identifier, kind, version, build].map(xml);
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
    <key>CFBundlePackageType</key><string>{kind}</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>{build}</string>
{extra}</dict>
</plist>
"#
    )
}

/// Describe one or more effects provided by the same bundle. Each pair
/// supplies the displayed product name and its four-character subtype.
pub fn audio_components<N: AsRef<str>, S: AsRef<str>>(
    entries: impl IntoIterator<Item = (N, S)>,
    vendor: &str,
    manufacturer: &str,
    version: u32,
    factory: &str,
) -> String {
    use std::fmt::Write;
    let [vendor, manufacturer, factory] = [vendor, manufacturer, factory].map(xml);
    let mut result = String::from("    <key>AudioComponents</key>\n    <array>\n");
    for (name, subtype) in entries {
        let name = xml(name.as_ref());
        let subtype = xml(subtype.as_ref());
        let _ = writeln!(
            result,
            r"    <dict>
        <key>type</key><string>aufx</string>
        <key>manufacturer</key><string>{manufacturer}</string>
        <key>subtype</key><string>{subtype}</string>
        <key>description</key><string>{name}</string>
        <key>name</key><string>{vendor}: {name}</string>
        <key>version</key><integer>{version}</integer>
        <key>factoryFunction</key><string>{factory}</string>
        <key>sandboxSafe</key><true/>
        <key>tags</key><array><string>Effects</string></array>
    </dict>"
        );
    }
    result.push_str("    </array>\n");
    result
}

/// Ad-hoc sign one staged bundle after its children and verify the result.
///
/// # Errors
/// Returns a signing, entitlement or verification failure with the tool output.
pub fn sign(path: &Path, entitlements: Option<&Path>) -> io::Result<()> {
    let mut sign = Command::new("/usr/bin/codesign");
    sign.args(["--force", "--sign", "-", "--timestamp=none"]);
    if let Some(file) = entitlements {
        sign.arg("--entitlements").arg(file);
    }
    run(sign.arg(path))?;
    let mut verify = Command::new("/usr/bin/codesign");
    verify.args(["--verify", "--strict"]);
    if path.extension().is_some_and(|ext| ext == "app") {
        verify.arg("--deep");
    }
    run(verify.arg(path))
}

// Keep successful parallel jobs quiet. Include both output streams on error
// because plutil and the signing tools report failures on different streams.
/// Run a bundle tool quietly, preserving both output streams on failure.
///
/// # Errors
/// Returns the invocation or nonzero exit error.
pub fn run(command: &mut Command) -> io::Result<()> {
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
