//! Check both format-specific downloads from the built manual in a real AU.
use airwindows_auv3_core::state::Dictionary;
use anyhow::{Context, Result, anyhow, ensure};
use objc2::rc::Retained;
use objc2_foundation::{
    NSData, NSDictionary, NSPropertyListReadOptions, NSPropertyListSerialization, NSString,
};
use std::{fs, path::Path};

fn read(path: &Path) -> Result<Retained<Dictionary>> {
    let bytes = NSData::with_bytes(&fs::read(path)?);
    // SAFETY: Foundation borrows the bytes for the call. A null format
    // out-parameter omits detection from the result.
    let plist = unsafe {
        NSPropertyListSerialization::propertyListWithData_options_format_error(
            &bytes,
            NSPropertyListReadOptions::empty(),
            std::ptr::null_mut(),
        )
    }
    .map_err(|e| anyhow!("{}: {e:?}", path.display()))?;
    let dict = plist
        .downcast::<NSDictionary>()
        .ok()
        .context("expected a property list dictionary")?;
    // SAFETY: Property list dictionaries always have NSString keys and
    // their values are Objective-C objects. Check NSData separately.
    Ok(unsafe { Retained::cast_unchecked(dict) })
}

fn data(dict: &Dictionary) -> Result<Retained<NSData>> {
    dict.objectForKey(&NSString::from_str("data"))
        .and_then(|value| value.downcast::<NSData>().ok())
        .context("AU state payload")
}

pub(super) fn check(root: &Path) -> Result<()> {
    let mut count = 0;
    for file in fs::read_dir(root)? {
        let path = file?.path();
        if path.extension().is_none_or(|ext| ext != "aupreset") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("preset filename")?;
        let desc = airwindows_processors::entries()
            .map(airwindows_processors::Entry::descriptor)
            .find(|d| d.plugin_name() == stem)
            .context("no matching processor")?;
        let original = read(&path)?;
        let extension = read(&root.join(format!("auv3/{stem}-AUv3.aupreset")))?;
        let (_view, unit) = super::create(desc, None)?;
        // SAFETY: The AU and parsed dictionaries live across each call.
        unsafe {
            unit.setShouldBypassEffect(true);
            unit.setFullState(Some(&original));
            ensure!(
                unit.shouldBypassEffect(),
                "{stem} accepted a foreign AUv2 preset"
            );
            unit.setFullState(Some(&extension));
            ensure!(
                !unit.shouldBypassEffect(),
                "{stem} rejected its own AUv3 preset"
            );
            let saved = unit.fullState().context("loaded preset")?;
            ensure!(
                data(&saved)? == data(&original)?,
                "{stem} preset controls changed"
            );
        }
        count += 1;
    }
    ensure!(count > 0, "no presets found");
    println!("Restored {count} AUv3 presets and rejected their AUv2 counterparts.");
    Ok(())
}
