//! Desktop products share the same app/extension layout and icon.
use super::{audio_components, manifest, run, sign, xml};
use crate::{component, copy, notices, reject_link};
use std::{
    fs,
    io::{self, Error},
    path::{Path, PathBuf},
    process::Command,
};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

/// Identity, release and user-facing text supplied by the desktop product.
/// Names and versions belong to the packaged workspace, not the build tool.
#[derive(Debug, Clone, Copy)]
pub struct Desktop<'a> {
    /// Executable name and prefix of the AUv3 executable.
    pub name: &'a str,
    /// Display vendor.
    pub vendor: &'a str,
    /// Identifier before the format suffix.
    pub identifier: &'a str,
    /// Three-component bundle version.
    pub version: &'a str,
    /// First-parent release number.
    pub build: &'a str,
    /// Four-character manufacturer.
    pub manufacturer: &'a str,
    /// AUv2 subtype.
    pub au_subtype: &'a str,
    /// Independent AUv3 subtype.
    pub auv3_subtype: &'a str,
    /// Packed Audio Component version.
    pub au_version: u32,
    /// AUv2 factory symbol.
    pub factory: &'a str,
    /// Principal class of the AUv3 view controller.
    pub controller: &'a str,
    /// Usage statement for the app's audio input.
    pub microphone: &'a str,
}

impl Desktop<'_> {
    /// Stage one app, CLAP, VST3 or AUv2 from a build directory. An app also
    /// embeds and signs its sibling AUv3 executable with the product entitlements.
    ///
    /// # Errors
    /// Rejects unsupported formats and invalid names. Returns filesystem, icon,
    /// property-list, signing and verification failures.
    pub fn bundle(
        &self,
        root: &Path,
        source: &Path,
        dist: &Path,
        format: &str,
    ) -> io::Result<PathBuf> {
        component(self.name)?;
        let app = App {
            name: self.name,
            identifier: self.identifier,
            version: self.version,
            build: self.build,
            controller: self.controller,
            microphone: Some(self.microphone),
        };
        let (ext, extra) = match format {
            "app" => {
                return app.bundle(
                    root,
                    source,
                    dist,
                    &self.component(self.auv3_subtype, self.controller),
                    &crate::NOTICES,
                );
            }
            "au" => ("component", self.component(self.au_subtype, self.factory)),
            "clap" | "vst3" => (format, String::new()),
            _ => return Err(Error::other(format!("unsupported bundle {format}"))),
        };
        let path = dist.join(format!("{}.{ext}", self.name));
        let contents = contents(&path)?;
        let resources = contents.join("Resources");
        reject_link(&resources)?;
        copy(source, contents.join("MacOS").join(self.name))?;
        notices(root, &resources)?;
        finish(
            &path,
            &app.metadata(self.name, format, "BNDL", &extra),
            None,
        )?;
        Ok(path)
    }

    fn component(&self, subtype: &str, factory: &str) -> String {
        audio_components(
            [(self.name, subtype)],
            self.vendor,
            self.manufacturer,
            self.au_version,
            factory,
        )
    }
}

/// An app containing one Audio Unit extension with one or many components.
/// The suite's container has no audio input. Standalone apps request it.
#[derive(Debug, Clone, Copy)]
pub struct App<'a> {
    /// App executable, also used as the prefix of its AUv3 executable.
    pub name: &'a str,
    /// Identifier before the .app suffix.
    pub identifier: &'a str,
    /// Three-component bundle version.
    pub version: &'a str,
    /// First-parent release number.
    pub build: &'a str,
    /// Principal AUAudioUnitFactory class.
    pub controller: &'a str,
    /// Microphone permission text for apps that capture audio.
    pub microphone: Option<&'a str>,
}

impl App<'_> {
    /// Sign and package a containing app and its sibling AUv3 executable.
    /// Pass trusted XML from [audio_components] and the product's notices.
    ///
    /// # Errors
    /// Rejects invalid names. Fails on missing inputs or invalid signatures.
    pub fn bundle(
        &self,
        root: &Path,
        source: &Path,
        dist: &Path,
        components: &str,
        documents: &[&str],
    ) -> io::Result<PathBuf> {
        let name = self.name;
        component(name)?;
        let path = dist.join(format!("{name}.app"));
        let contents = contents(&path)?;
        let resources = contents.join("Resources");
        reject_link(&resources)?;
        copy(source, contents.join("MacOS").join(name))?;
        for &doc in documents {
            component(doc)?;
            copy(&root.join(doc), resources.join(doc))?;
        }
        self.extension(root, source, &contents, components)?;
        let icon_file = resources.join(format!("{name}.icns"));
        reject_link(&icon_file)?;
        fs::create_dir_all(&resources)?;
        fs::write(icon_file, icon()?)?;
        let mut extra = format!(
            r"    <key>CFBundleIconFile</key><string>{}.icns</string>
    <key>NSHighResolutionCapable</key><true/>
",
            xml(name)
        );
        if let Some(text) = self.microphone {
            use std::fmt::Write;
            let _ = writeln!(
                extra,
                "    <key>NSMicrophoneUsageDescription</key><string>{}</string>",
                xml(text)
            );
        }
        finish(&path, &self.metadata(name, "app", "APPL", &extra), None)?;
        Ok(path)
    }

    fn metadata(&self, name: &str, id: &str, kind: &str, extra: &str) -> String {
        let id = format!("{}.{id}", self.identifier);
        let extra = format!("    <key>LSMinimumSystemVersion</key><string>14.0</string>\n{extra}");
        manifest(name, &id, kind, self.version, self.build, &extra)
    }

    fn extension(&self, root: &Path, source: &Path, app: &Path, component: &str) -> io::Result<()> {
        let executable = format!("{}AUv3", self.name);
        let plugins = app.join("PlugIns");
        reject_link(&plugins)?;
        let path = plugins.join(format!("{executable}.appex"));
        let dir = contents(&path)?;
        copy(
            &source.with_file_name(&executable),
            dir.join("MacOS").join(&executable),
        )?;
        let controller = xml(self.controller);
        let extension = format!(
            r"    <key>NSExtension</key>
    <dict>
        <key>NSExtensionPointIdentifier</key><string>com.apple.AudioUnit-UI</string>
        <key>NSExtensionPrincipalClass</key><string>{controller}</string>
        <key>NSExtensionAttributes</key>
        <dict>
{component}        </dict>
    </dict>
"
        );
        let entitlements = root
            .join("auv3")
            .join(format!("{}.entitlements", self.name));
        finish(
            &path,
            &self.metadata(&executable, "app.auv3", "XPC!", &extension),
            Some(&entitlements),
        )
    }
}

fn contents(bundle: &Path) -> io::Result<PathBuf> {
    reject_link(bundle)?;
    let contents = bundle.join("Contents");
    reject_link(&contents)?;
    reject_link(&contents.join("MacOS"))?;
    Ok(contents)
}

fn finish(path: &Path, metadata: &str, entitlements: Option<&Path>) -> io::Result<()> {
    let plist = path.join("Contents/Info.plist");
    reject_link(&plist)?;
    fs::write(&plist, metadata)?;
    run(Command::new("/usr/bin/plutil").arg("-lint").arg(&plist))?;
    sign(path, entitlements)
}

// Reuse the editor's three strokes on the Dock. Each native size gets its own render.
fn icon() -> io::Result<Vec<u8>> {
    let mut bytes = b"icns\0\0\0\0".to_vec();
    for (code, size) in [
        (b"icp4", 16),
        (b"icp5", 32),
        (b"icp6", 64),
        (b"ic07", 128),
        (b"ic08", 256),
        (b"ic09", 512),
        (b"ic10", 1024),
    ] {
        let mut pixels =
            Pixmap::new(size, size).ok_or_else(|| Error::other("allocating app icon"))?;
        let scale = size as f32 / 64.;
        let mut paint = Paint::default();
        paint.set_color_rgba8(27, 31, 33, 255);
        let mut bg = PathBuilder::new();
        bg.move_to(18., 6.);
        bg.line_to(46., 6.);
        bg.cubic_to(54., 6., 58., 10., 58., 18.);
        bg.line_to(58., 46.);
        bg.cubic_to(58., 54., 54., 58., 46., 58.);
        bg.line_to(18., 58.);
        bg.cubic_to(10., 58., 6., 54., 6., 46.);
        bg.line_to(6., 18.);
        bg.cubic_to(6., 10., 10., 6., 18., 6.);
        bg.close();
        let transform = Transform::from_scale(scale, scale);
        pixels.fill_path(
            &bg.finish().ok_or_else(|| Error::other("icon face"))?,
            &paint,
            FillRule::Winding,
            transform,
            None,
        );
        let mut strokes = PathBuilder::new();
        for x in [15.5, 24.5, 33.5] {
            strokes.move_to(x, 41.5);
            strokes.line_to(x + 10., 22.5);
            strokes.line_to(x + 15., 22.5);
            strokes.line_to(x + 5., 41.5);
            strokes.close();
        }
        paint.set_color_rgba8(255, 144, 61, 255);
        pixels.fill_path(
            &strokes.finish().ok_or_else(|| Error::other("icon mark"))?,
            &paint,
            FillRule::Winding,
            transform,
            None,
        );
        let png = pixels.encode_png().map_err(Error::other)?;
        bytes.extend(code);
        bytes.extend(((png.len() + 8) as u32).to_be_bytes());
        bytes.extend(png);
    }
    let len = bytes.len() as u32;
    bytes[4..8].copy_from_slice(&len.to_be_bytes());
    Ok(bytes)
}
