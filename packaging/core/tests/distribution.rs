//! Exercise the shared packaging surface without building any plug-in.
use airwindows_packaging::{Target, archive, copy, notices};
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
    assert!(Target::Native.vst3_path("../invalid").is_err());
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

#[cfg(target_pointer_width = "64")]
#[test]
fn desktop_checks_the_app_extension_notices_and_lv2() -> io::Result<()> {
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
    let binary = |file: &str| -> io::Result<()> {
        let path = out.join(file);
        fs::create_dir_all(path.parent().expect("parent"))?;
        fs::copy(std::env::current_exe()?, path)?;
        Ok(())
    };
    let app = if cfg!(target_os = "macos") {
        for item in ["app", "component", "clap", "vst3"] {
            binary(&format!("Sound.{item}/Contents/MacOS/Sound"))?;
        }
        "Sound.app/Contents/MacOS/Sound"
    } else {
        binary("Sound.clap")?;
        binary(Target::Native.vst3_path("Sound")?.to_str().expect("UTF-8"))?;
        if cfg!(windows) { "Sound.exe" } else { "Sound" }
    };
    binary(app)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(out.join(app), fs::Permissions::from_mode(0o644))?;
        assert!(archive::desktop(&out, "Sound", "46", Target::Native, false).is_err());
        fs::set_permissions(out.join(app), fs::Permissions::from_mode(0o755))?;
    }
    if cfg!(target_os = "macos") {
        let ext = "Sound.app/Contents/PlugIns/SoundAUv3.appex/Contents";
        binary(&format!("{ext}/MacOS/SoundAUv3"))?;
        assert!(archive::desktop(&out, "Sound", "46", Target::Native, false).is_err());
        fixture(&out, &format!("{ext}/Info.plist"))?;
        fixture(&out, "Sound.app/Contents/Resources/guide.txt")?;
    } else {
        fixture(&out, "Sound.vst3/Contents/other/Sound.old")?;
    }
    let lv2 = cfg!(target_os = "linux");
    if lv2 {
        binary("Sound.lv2/Sound.so")?;
        for name in ["manifest.ttl", "plugin.ttl"] {
            fixture(&out, &format!("Sound.lv2/{name}"))?;
        }
        assert!(archive::desktop(&out, "Sound", "46", Target::Native, true).is_err());
        archive::desktop(&out, "Sound", "46", Target::Native, false)?;
        fixture(&out, "Sound.lv2/presets.ttl")?;
        fixture(&out, "Sound.lv2/lib-old.so")?;
        let path = archive::desktop(&out, "Sound", "46", Target::Native, false)?;
        let zip = ZipArchive::new(File::open(path)?)?;
        assert_eq!(zip.len(), 10);
        assert!(
            !zip.file_names()
                .any(|n| n.is_ok_and(|s| s.ends_with("presets.ttl")))
        );
    }
    for wrong in ["Sound 45", "Sound 460", "Another 46", ""] {
        fs::write(&instructions, wrong)?;
        let error =
            archive::desktop(&out, "Sound", "46", Target::Native, lv2).expect_err("stale staging");
        assert!(error.to_string().contains("INSTALL.txt"));
    }
    fs::write(&instructions, "Sound 46\r\n========\r\n")?;
    let path = archive::desktop(&out, "Sound", "46", Target::Native, lv2)?;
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
    if cfg!(target_os = "macos") {
        zip.by_name(&format!("{label}/Sound.app/Contents/Resources/guide.txt"))?;
    } else {
        assert_eq!(zip.len(), if lv2 { 11 } else { 7 });
        assert!(out.join("Sound.vst3/Contents/other/Sound.old").is_file());
    }
    assert_eq!(
        zip.by_name(&format!("{label}/Sound.lv2/presets.ttl"))
            .is_ok(),
        lv2
    );
    drop(zip);
    #[cfg(unix)]
    {
        // A link to an otherwise valid tree is never an archive source.
        let contents = out.join("Sound.vst3/Contents");
        let moved = out.join("stashed");
        let previous = fs::read(&path)?;
        fs::rename(&contents, &moved)?;
        std::os::unix::fs::symlink(&moved, &contents)?;
        assert!(archive::desktop(&out, "Sound", "46", Target::Native, lv2).is_err());
        assert_eq!(fs::read(&path)?, previous);
        fs::remove_file(&contents)?;
        fs::rename(moved, contents)?;
    }
    let bad = out.join(Target::Native.vst3_path("Sound")?);
    fs::write(&bad, b"incorrect executable")?;
    assert!(archive::desktop(&out, "Sound", "46", Target::Native, lv2).is_err());
    fs::copy(std::env::current_exe()?, &bad)?;
    fs::remove_file(out.join("LICENSE"))?;
    assert!(archive::desktop(&out, "Sound", "46", Target::Native, lv2).is_err());
    Ok(())
}

#[cfg(target_arch = "x86")]
#[test]
fn x86_archive_contains_only_plugins_for_a_32_bit_host() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let dist = root.join("dist");
    for file in ["LICENSE", "THIRD_PARTY.md", "DEPENDENCIES.txt"] {
        fixture(root, file)?;
    }
    notices(root, &dist)?;
    fs::write(dist.join("INSTALL.txt"), "Sound 42\n")?;
    fixture(&dist, if cfg!(windows) { "Sound.exe" } else { "Sound" })?;
    let vst = Target::I686.vst3_path("Sound")?;
    assert_eq!(Target::Native.vst3_path("Sound")?, vst);
    let mut binaries = vec![vst, "Sound.clap".into()];
    if cfg!(target_os = "linux") {
        for name in ["manifest.ttl", "plugin.ttl"] {
            fixture(&dist, &format!("Sound.lv2/{name}"))?;
        }
        binaries.push("Sound.lv2/Sound.so".into());
    }
    for file in &binaries {
        let path = dist.join(file);
        fs::create_dir_all(path.parent().expect("parent"))?;
        fs::copy(std::env::current_exe()?, path)?;
    }
    let other = if cfg!(windows) {
        "Sound.vst3/Contents/x86_64-win/Sound.vst3"
    } else {
        "Sound.vst3/Contents/x86_64-linux/Sound.so"
    };
    fixture(&dist, other)?;
    if cfg!(target_os = "linux") {
        fixture(&dist, "Sound.lv2/lib-old.so")?;
        fixture(&dist, "Sound.lv2/presets.ttl")?;
    }
    let archive = archive::desktop(&dist, "Sound", "42", Target::I686, false)?;
    assert_eq!(fs::read_to_string(dist.join(other))?, other);
    if cfg!(target_os = "linux") {
        assert_eq!(
            fs::read_to_string(dist.join("Sound.lv2/lib-old.so"))?,
            "Sound.lv2/lib-old.so"
        );
        assert!(dist.join("Sound.lv2/presets.ttl").is_file());
    }
    let label = format!("Sound-42-{}-i686", std::env::consts::OS);
    assert!(archive.ends_with(format!("{label}.zip")));
    let mut zip = ZipArchive::new(File::open(&archive)?)?;
    assert_eq!(
        zip.len(),
        binaries.len() + 4 + if cfg!(windows) { 0 } else { 2 }
    );
    for file in binaries {
        let member = format!("{label}/{}", file.to_string_lossy().replace('\\', "/"));
        let mut contents = Vec::new();
        io::copy(&mut zip.by_name(&member)?, &mut contents)?;
        Target::I686.verify_image(&contents)?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn caller_controls_apple_component_and_bundle_versions() {
    use airwindows_packaging::macos::{audio_components, manifest};
    let part = audio_components(
        [("Sound", "ABCD"), ("Level <1>", "EFGH")],
        "A & B",
        "rsAw",
        46 << 16,
        "MyFactory",
    );
    let body = manifest("Sound", "example.Sound.au", "BNDL", "46.0.0", "46", &part);
    for expected in [
        "A &amp; B: Sound",
        "A &amp; B: Level &lt;1&gt;",
        "<string>ABCD</string>",
        "<string>EFGH</string>",
        "example.Sound.au",
        "<string>46.0.0</string>",
        "<string>46</string>",
        "<integer>3014656</integer>",
        "MyFactory",
    ] {
        assert!(body.contains(expected), "{expected}");
    }
}
