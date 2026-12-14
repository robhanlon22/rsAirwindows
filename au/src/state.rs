//! Standard AU `ClassInfo` envelope with a versioned, little-endian payload.
use crate::{MANUFACTURER, Plugin, TYPE};
use objc2_core_foundation::{CFData, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use std::sync::atomic::Ordering::Relaxed;

type Preset = CFDictionary<CFString, CFType>;

pub(super) fn save(unit: &Plugin) -> *mut Preset {
    let mut data = Vec::with_capacity(5 + unit.controls.params.len() * 4);
    data.extend_from_slice(b"rs01");
    data.push(u8::from(unit.controls.bypass.load(Relaxed)));
    for value in &unit.controls.params {
        data.extend(value.load(Relaxed).to_le_bytes());
    }
    let dict = Preset::from_slices(
        &[
            &CFString::from_str("version"),
            &CFString::from_str("type"),
            &CFString::from_str("subtype"),
            &CFString::from_str("manufacturer"),
            &CFString::from_str("name"),
            &CFString::from_str("data"),
        ],
        &[
            &CFNumber::new_i32(0),
            &CFNumber::new_i32(TYPE.cast_signed()),
            &CFNumber::new_i32(unit.subtype.cast_signed()),
            &CFNumber::new_i32(MANUFACTURER.cast_signed()),
            &CFString::from_str(&unit.desc.plugin_name()),
            &CFData::from_bytes(&data),
        ],
    );
    // Transfer the +1 reference to the host.
    CFRetained::into_raw(dict).as_ptr()
}

/// Restore a host-provided AU preset.
///
/// # Safety
/// A dictionary must follow the AU property-list contract. Its keys are
/// strings and its values are live Core Foundation objects.
pub(super) unsafe fn load(unit: &Plugin, obj: &CFType) -> Option<()> {
    let dict = obj.downcast_ref::<CFDictionary>()?;
    // SAFETY: AU property-list dictionaries have string keys and CFType values.
    // Types of individual values are checked below before use.
    let dict: &Preset = unsafe { dict.cast_unchecked() };
    let integer = |name| {
        dict.get(&CFString::from_str(name))?
            .downcast_ref::<CFNumber>()?
            .as_i32()
    };
    if integer("version")? != 0
        || integer("type")? != TYPE.cast_signed()
        || integer("subtype")? != unit.subtype.cast_signed()
        || integer("manufacturer")? != MANUFACTURER.cast_signed()
    {
        return None;
    }
    let props = dict.get(&CFString::from_str("data"))?;
    let data = props.downcast_ref::<CFData>()?;
    if usize::try_from(data.length()).ok()? != 5 + unit.controls.params.len() * 4 {
        return None;
    }
    let data = data.to_vec();
    if !data.starts_with(b"rs01") || data[4] > 1 {
        return None;
    }
    // Reject the entire payload before modifying a single parameter.
    let values = data[5..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&x| f32::from_le_bytes(x));
    if !values.clone().all(|value| (0.0..=1.0).contains(&value)) {
        return None;
    }
    unit.controls.restore(values, data[4] == 1).ok()
}
