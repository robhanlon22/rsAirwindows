//! Exercise the shared packaging surface without building any plug-in.
use airwindows_packaging::{archive, copy, notices, vst3_path};
use std::{
    fs::{self, File},
    io,
    path::Path,
};
use zip::ZipArchive;

fn fixture(root: &Path, file: &str) -> io::Result<()> {
    let path = root.join(file);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, file)
}

#[test]
fn staging_and_archive_do_not_pick_up_unselected_files() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let out = root.join("out.zip");
    fixture(root, "a/library")?;
    fixture(root, "a/.DS_Store")?;
    fixture(root, "other/not-for-release")?;
    copy(&root.join("a/library"), root.join("a/copy"))?;
    archive::write(root, &out, "", &["a"], |p| p.ends_with("library"))?;
    let mut zip = ZipArchive::new(File::open(&out)?)?;
    assert_eq!(zip.len(), 2);
    assert_eq!(zip.by_index(0)?.name()?, "a/copy");
    assert_eq!(
        zip.by_index(0)?.unix_mode().expect("permissions") & 0o777,
        0o644
    );
    assert_eq!(
        zip.by_index(1)?.unix_mode().expect("permissions") & 0o777,
        0o755
    );
    let bytes = fs::read(&out)?;
    for bad in ["..", "/etc", r"staging\member", "does-not-exist"] {
        assert!(archive::write(root, &out, "", &[bad], |_| false).is_err());
        assert_eq!(fs::read(&out)?, bytes);
    }
    assert!(vst3_path("../invalid").is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn staging_rejects_links_in_the_selection_and_at_the_destination() -> io::Result<()> {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    fixture(root, "a/library")?;
    let out = root.join("out.zip");
    let target = root.join("a/library");
    let link = root.join("a/link");
    symlink(&target, &link)?;
    assert!(archive::write(root, &out, "", &["a"], |_| false).is_err());
    assert!(!out.exists());
    fs::remove_file(link)?;
    symlink(&target, &out)?;
    assert!(archive::write(root, &out, "", &["a"], |_| false).is_err());
    assert!(copy(&target, &out).is_err());
    assert_eq!(fs::read_to_string(target)?, "a/library");
    Ok(())
}

#[test]
fn desktop_checks_the_app_extension_notices_and_optional_lv2() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let out = root.join("dist");
    for file in ["LICENSE", "THIRD_PARTY.md", "DEPENDENCIES.txt"] {
        fixture(root, file)?;
    }
    notices(root, &out)?;
    let instructions = out.join("INSTALL.txt");
    fs::write(&instructions, "Sound 46\r\n")?;
    fixture(&out, "old-build")?;
    let app = if cfg!(target_os = "macos") {
        for item in ["app", "component", "clap", "vst3"] {
            fixture(&out, &format!("Sound.{item}/Contents/MacOS/Sound"))?;
        }
        "Sound.app/Contents/MacOS/Sound"
    } else {
        fixture(&out, "Sound.clap")?;
        fixture(&out, vst3_path("Sound")?.to_str().expect("UTF-8"))?;
        if cfg!(windows) { "Sound.exe" } else { "Sound" }
    };
    fixture(&out, app)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(out.join(app), fs::Permissions::from_mode(0o644))?;
        assert!(archive::desktop(&out, "Sound", "46", false).is_err());
        fs::set_permissions(out.join(app), fs::Permissions::from_mode(0o755))?;
    }
    if cfg!(target_os = "macos") {
        let ext = "Sound.app/Contents/PlugIns/SoundAUv3.appex/Contents";
        fixture(&out, &format!("{ext}/MacOS/SoundAUv3"))?;
        assert!(archive::desktop(&out, "Sound", "46", false).is_err());
        fixture(&out, &format!("{ext}/Info.plist"))?;
    }
    let lv2 = cfg!(target_os = "linux");
    if lv2 {
        for name in ["Sound.so", "manifest.ttl", "plugin.ttl"] {
            fixture(&out, &format!("Sound.lv2/{name}"))?;
        }
        assert!(archive::desktop(&out, "Sound", "46", true).is_err());
        fixture(&out, "Sound.lv2/presets.ttl")?;
    }
    for wrong in ["Sound 45", "Sound 460", "Another 46", ""] {
        fs::write(&instructions, wrong)?;
        let error = archive::desktop(&out, "Sound", "46", lv2).expect_err("stale staging");
        assert!(error.to_string().contains("INSTALL.txt"));
    }
    fs::write(&instructions, "Sound 46\r\n========\r\n")?;
    let path = archive::desktop(&out, "Sound", "46", lv2)?;
    let label = path.file_stem().expect("archive name").to_string_lossy();
    assert!(label.starts_with("Sound-46-"));
    let mut zip = ZipArchive::new(File::open(&path)?)?;
    assert_ne!(
        zip.by_name(&format!("{label}/{app}"))?
            .unix_mode()
            .expect("permissions")
            & 0o111,
        0
    );
    assert!(zip.by_name(&format!("{label}/old-build")).is_err());
    assert_eq!(
        zip.by_name(&format!("{label}/Sound.lv2/presets.ttl"))
            .is_ok(),
        lv2
    );
    fs::remove_file(out.join("LICENSE"))?;
    assert!(archive::desktop(&out, "Sound", "46", lv2).is_err());
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn caller_controls_apple_component_and_bundle_versions() {
    use airwindows_packaging::macos::{audio_component, manifest};
    let part = audio_component("Sound", "A & B", "rsAw", "ABCD", 46 << 16, "MyFactory");
    let body = manifest("Sound", "example.Sound.au", "BNDL", "46.0.0", "46", &part);
    for expected in [
        "A &amp; B: Sound",
        "example.Sound.au",
        "<string>46.0.0</string>",
        "<string>46</string>",
        "<integer>3014656</integer>",
        "MyFactory",
    ] {
        assert!(body.contains(expected), "{expected}");
    }
}
