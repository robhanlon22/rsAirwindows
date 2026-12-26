//! Standard AU state dictionaries. Only the product knows its binary payload.
#![forbid(unsafe_code)]
use objc2::{rc::Retained, runtime::AnyObject};
use objc2_audio_toolbox::AudioComponentDescription;
use objc2_foundation::{NSData, NSDictionary, NSNumber, NSString};

/// The property list exchanged through fullState and fullStateForDocument.
pub type Dictionary = NSDictionary<NSString, AnyObject>;

/// Save a version-zero AU property list with the component's exact identity.
pub fn save(id: &AudioComponentDescription, name: &str, data: &[u8]) -> Retained<Dictionary> {
    Dictionary::from_slices(
        &[
            &*NSString::from_str("version"),
            &*NSString::from_str("type"),
            &*NSString::from_str("subtype"),
            &*NSString::from_str("manufacturer"),
            &*NSString::from_str("name"),
            &*NSString::from_str("data"),
        ],
        &[
            &NSNumber::new_i32(0),
            &NSNumber::new_i32(id.componentType.cast_signed()),
            &NSNumber::new_i32(id.componentSubType.cast_signed()),
            &NSNumber::new_i32(id.componentManufacturer.cast_signed()),
            &NSString::from_str(name),
            &NSData::with_bytes(data),
        ],
    )
}

/// Reject foreign components, invalid envelopes and unexpected lengths
/// before copying the payload for product-specific validation.
pub fn load(id: &AudioComponentDescription, dict: &Dictionary, length: usize) -> Option<Vec<u8>> {
    let get = |key: &str| dict.objectForKey(&NSString::from_str(key));
    for (key, expected) in [
        ("version", 0),
        ("type", id.componentType),
        ("subtype", id.componentSubType),
        ("manufacturer", id.componentManufacturer),
    ] {
        let number = get(key)?.downcast::<NSNumber>().ok()?;
        if number.longLongValue() != i64::from(expected.cast_signed()) {
            return None;
        }
    }
    let data = get("data")?.downcast::<NSData>().ok()?;
    (data.len() == length).then(|| data.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_every_component_field_and_payload_size() {
        let id = AudioComponentDescription {
            componentType: u32::from_be_bytes(*b"aufx"),
            componentSubType: u32::from_be_bytes(*b"AB01"),
            componentManufacturer: u32::from_be_bytes(*b"rsAw"),
            componentFlags: 0,
            componentFlagsMask: 0,
        };
        let original = b"\0\xffstate";
        let dict = save(&id, "One", original);
        assert_eq!(
            load(&id, &dict, original.len()).as_deref(),
            Some(original.as_slice())
        );
        assert!(load(&id, &dict, 1).is_none());
        for foreign in [
            AudioComponentDescription {
                componentType: 0,
                ..id
            },
            AudioComponentDescription {
                componentSubType: 0,
                ..id
            },
            AudioComponentDescription {
                componentManufacturer: 0,
                ..id
            },
        ] {
            assert!(load(&foreign, &dict, original.len()).is_none());
        }
    }
}
