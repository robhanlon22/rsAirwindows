//! Inspect the staged app independently of the metadata generator.
use airwindows_dsp::Metadata;
use airwindows_packaging::Target;
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{path::Path, process::Command};

fn manifest(path: &Path, name: &str, identifier: &str, kind: &str) -> Result<Value> {
    let contents = path.join("Contents");
    Target::Native.verify_binary(&contents.join("MacOS").join(name))?;
    let output = Command::new("/usr/bin/plutil")
        .args(["-convert", "json", "-o", "-"])
        .arg(contents.join("Info.plist"))
        .output()?;
    ensure!(output.status.success(), "reading {name} property list");
    let plist: Value = serde_json::from_slice(&output.stdout)?;
    ensure!(plist["CFBundleIdentifier"] == identifier);
    ensure!(plist["CFBundleExecutable"] == name);
    ensure!(plist["CFBundlePackageType"] == kind);
    ensure!(plist["CFBundleShortVersionString"] == env!("CARGO_PKG_VERSION"));
    ensure!(plist["CFBundleVersion"] == env!("CARGO_PKG_VERSION_MAJOR"));
    Ok(plist)
}

pub(super) fn verify(app: &Path) -> Result<()> {
    ensure!(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(app)
            .status()?
            .success(),
        "invalid app or extension signature"
    );
    let plist = manifest(app, "rsAirwindows", "rsAirwindows.Suite.app", "APPL")?;
    ensure!(plist.get("NSMicrophoneUsageDescription").is_none());
    let extension = app.join("Contents/PlugIns/rsAirwindowsAUv3.appex");
    let plist = manifest(
        &extension,
        "rsAirwindowsAUv3",
        "rsAirwindows.Suite.app.auv3",
        "XPC!",
    )?;
    let spec = &plist["NSExtension"];
    ensure!(spec["NSExtensionPointIdentifier"] == "com.apple.AudioUnit-UI");
    let principal = "RSAirwindowsSuiteViewController";
    ensure!(spec["NSExtensionPrincipalClass"] == principal);
    let list = spec["NSExtensionAttributes"]["AudioComponents"]
        .as_array()
        .context("missing AudioComponents")?;
    ensure!(list.len() == airwindows_catalog::entries().len());
    for (entry, info) in airwindows_catalog::entries().zip(list) {
        let desc = entry.metadata;
        let id = super::subtype(desc).to_be_bytes();
        ensure!(info["type"] == "aufx" && info["manufacturer"] == "rsAw");
        ensure!(
            info["subtype"] == str::from_utf8(&id)?,
            "wrong subtype for {}",
            desc.name
        );
        ensure!(info["name"] == format!("rsAirwindows: rs{}", desc.name));
        ensure!(info["version"] == Metadata::AU_VERSION);
        ensure!(info["sandboxSafe"] == true);
        ensure!(info["factoryFunction"] == principal);
    }
    println!(
        "Verified both signatures and {} AudioComponents in {}.",
        list.len(),
        app.display()
    );
    Ok(())
}
