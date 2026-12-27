//! Add the native appearance variants alongside the standalone ICNS file.
use super::Icon;
use crate::{copy, macos::run, reject_link};
use serde_json::json;
use std::{
    fs,
    io::{self, Error},
    path::Path,
    process::Command,
};

fn has_icon_composer() -> bool {
    // Command Line Tools and older Xcode versions can still build the app.
    Command::new("/usr/bin/xcodebuild")
        .arg("-version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            String::from_utf8_lossy(&output.stdout)
                .strip_prefix("Xcode ")?
                .split(['.', '\n'])
                .next()?
                .parse::<u32>()
                .ok()
        })
        .is_some_and(|version| version >= 26)
}

impl Icon {
    pub(in crate::macos) fn catalog(self, resources: &Path) -> io::Result<bool> {
        let catalog = resources.join("Assets.car");
        reject_link(&catalog)?;
        if !has_icon_composer() {
            if catalog.exists() {
                return Err(Error::other(
                    "use an empty staging directory to package without Xcode 26 or later",
                ));
            }
            return Ok(false);
        }
        let work = tempfile::tempdir()?;
        let source = work.path().join("AppIcon.icon");
        fs::create_dir_all(source.join("Assets"))?;
        self.render(1024, false)?
            .save_png(source.join("Assets/Solid.png"))
            .map_err(Error::other)?;
        let night = match self {
            Self::Square => "srgb:0.14510,0.16863,0.23922,1.00000",
            Self::Stack => "srgb:0.22353,0.14902,0.22353,1.00000",
            Self::Ring => "srgb:0.08627,0.19216,0.20000,1.00000",
        };
        let document = json!({
            "fill-specializations": [
                {"value": {"solid": "srgb:0.87059,0.87059,0.84706,1.00000"}},
                {"appearance": "dark", "value": {"solid": night}}
            ],
            "groups": [{
                "layers": [{
                    "name": "Solid", "image-name": "Solid.png", "glass": false,
                    "position": {"scale": 1.225, "translation-in-points": [0, 0]}
                }],
                "shadow": {"kind": "neutral", "opacity": 0},
                "specular": false,
                "translucency": {"enabled": false, "value": 0.5}
            }],
            "supported-platforms": {"squares": ["macOS"]}
        });
        fs::write(source.join("icon.json"), document.to_string())?;
        // Keep the compiler's extra plist and flattened copy out of the bundle.
        run(Command::new("/usr/bin/xcrun")
            .arg("actool")
            .arg(&source)
            .arg("--compile")
            .arg(work.path())
            .args(["--platform", "macosx", "--target-device", "mac"])
            .args([
                "--minimum-deployment-target",
                "14.0",
                "--app-icon",
                "AppIcon",
            ])
            .arg("--output-partial-info-plist")
            .arg(work.path().join("icon.plist")))?;
        copy(&work.path().join("Assets.car"), catalog)?;
        Ok(true)
    }
}

#[test]
fn both_appearances_are_compiled_into_the_app_catalog() -> io::Result<()> {
    for icon in [Icon::Square, Icon::Stack, Icon::Ring] {
        let dir = tempfile::tempdir()?;
        if !icon.catalog(dir.path())? {
            return Ok(());
        }
        let info = Command::new("/usr/bin/assetutil")
            .current_dir(dir.path())
            .args(["--info", "Assets.car"])
            .output()?;
        assert!(info.status.success());
        let assets: Vec<serde_json::Value> = serde_json::from_slice(&info.stdout)?;
        for mode in ["NSAppearanceNameAqua", "NSAppearanceNameDarkAqua"] {
            assert!(
                assets.iter().any(|asset| {
                    asset["Name"] == "AppIcon"
                        && asset["Appearance"] == mode
                        && asset["AssetType"] == "IconImageStack"
                }),
                "missing {mode} for {icon:?}"
            );
        }
    }
    Ok(())
}
