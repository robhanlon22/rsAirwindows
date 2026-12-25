//! Inspect the staged property lists independently of the code that wrote them.
use anyhow::{Context, Result, ensure};
use std::{path::Path, process::Command};

/// Host expectations for one desktop product and its plug-ins on macOS.
/// Supply the published identities independently of the packager.
#[derive(Clone, Copy, Debug)]
pub struct DesktopBundles<'a> {
    /// Bundle filename stem, without the extension.
    pub name: &'a str,
    /// Bundle identifier prefix, without the format suffix.
    pub identifier: &'a str,
    /// Decimal first-parent release number, or "0" for a local build.
    pub number: &'a str,
    /// Four-character Audio Unit component subtype.
    pub au_subtype: &'a str,
    /// Four-character Audio Unit extension subtype.
    pub auv3_subtype: &'a str,
    /// AUv2 factory symbol.
    pub factory: &'a str,
    /// AUv3 principal class and factory. Use `None` for a plug-ins-only build.
    pub controller: Option<&'a str>,
}

impl DesktopBundles<'_> {
    /// Check CLAP, VST3, AUv2 and, when requested, the app and embedded AUv3.
    ///
    /// # Errors
    /// Returns an error if the number is out of range, a required bundle
    /// cannot be read, or a property has the wrong type or value.
    pub fn check(&self, root: &Path) -> Result<()> {
        let packed = (u32::from(self.number.parse::<u16>()?) << 16).to_string();
        let name = self.name;
        for (suffix, id) in [
            ("clap", "clap"),
            ("vst3", "vst3"),
            ("component", "au"),
            ("app", "app"),
            (
                &format!("app/Contents/PlugIns/{name}AUv3.appex"),
                "app.auv3",
            ),
        ] {
            if self.controller.is_none() && matches!(id, "app" | "app.auv3") {
                continue;
            }
            let file = root.join(format!("{name}.{suffix}/Contents/Info.plist"));
            let string = |key: &str, value: &str| check_key(&file, key, "string", value);
            string("CFBundleIdentifier", &format!("{}.{id}", self.identifier))?;
            string("CFBundleVersion", self.number)?;
            string(
                "CFBundleShortVersionString",
                &format!("{}.0.0", self.number),
            )?;
            let (prefix, subtype, factory) = match (id, self.controller) {
                ("au", _) => ("AudioComponents.0", self.au_subtype, self.factory),
                ("app.auv3", Some(controller)) => {
                    string("NSExtension.NSExtensionPrincipalClass", controller)?;
                    (
                        "NSExtension.NSExtensionAttributes.AudioComponents.0",
                        self.auv3_subtype,
                        controller,
                    )
                }
                _ => continue,
            };
            string(&format!("{prefix}.type"), "aufx")?;
            string(&format!("{prefix}.manufacturer"), "rsAw")?;
            string(&format!("{prefix}.subtype"), subtype)?;
            string(&format!("{prefix}.factoryFunction"), factory)?;
            check_key(&file, &format!("{prefix}.version"), "integer", &packed)?;
        }
        Ok(())
    }
}

fn check_key(file: &Path, key: &str, kind: &str, expected: &str) -> Result<()> {
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", key, "raw", "-expect", kind, "-o", "-"])
        .arg(file)
        .output()
        .context("reading bundle metadata")?;
    let actual = String::from_utf8_lossy(&output.stdout);
    ensure!(
        output.status.success() && actual.trim_end_matches('\n') == expected,
        "{} expected {key} = {expected} ({kind}), got {actual}{}",
        file.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

#[test]
fn bundle_and_component_versions_must_have_their_native_types() {
    let plist = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/versions.plist");
    let version = "AudioComponents.0.version";
    check_key(&plist, "CFBundleVersion", "string", "12").unwrap();
    check_key(&plist, version, "integer", "786432").unwrap();
    assert!(check_key(&plist, version, "string", "786432").is_err());
    assert!(check_key(&plist, version, "integer", "12").is_err());
    assert!(check_key(&plist, "CFBundleVersion", "integer", "12").is_err());
    assert!(check_key(&plist, "CFBundleIdentifier", "string", "").is_err());
}
