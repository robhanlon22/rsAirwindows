//! LV2 host features and scratch audio for Linux plug-ins.
//! The product supplies the descriptors, URI namespace, ports and DSP.
#![cfg(target_os = "linux")]

mod audio;
pub use audio::Stereo;
#[cfg(feature = "ui")]
pub mod ui;

use lv2_sys::{LV2_Feature, LV2_INSTANCE_ACCESS_URI, LV2_URID__map, LV2_URID_Map};
use std::ffi::{CStr, c_void};

/// Look up a non-null feature payload. The key includes its trailing NUL,
/// as in the URI constants from `lv2-sys`.
///
/// # Safety
/// The host lends a null-terminated list of live feature pointers with
/// NUL-terminated URIs, or a null pointer. Respect each payload's lifetime.
pub unsafe fn feature(features: *const *const LV2_Feature, key: &[u8]) -> Option<*mut c_void> {
    if features.is_null() {
        return None;
    }
    let mut cursor = features;
    // SAFETY: An LV2 feature list ends at the first null pointer.
    while let Some(f) = unsafe { (*cursor).as_ref() } {
        // SAFETY: The host keeps each feature's URI alive for this call.
        if !f.URI.is_null() && unsafe { CStr::from_ptr(f.URI) }.to_bytes_with_nul() == key {
            return (!f.data.is_null()).then_some(f.data);
        }
        // SAFETY: The current feature is not the terminator.
        cursor = unsafe { cursor.add(1) };
    }
    None
}

/// Resolve a URI at instantiation. A missing mapping or zero ID is an error.
///
/// # Safety
/// As for [feature]. A present URID map must point to a live host mapper
/// that can be called from this thread.
pub unsafe fn map(features: *const *const LV2_Feature, uri: &CStr) -> Option<u32> {
    // SAFETY: The URID map feature points to this structure for the call.
    let mapper = unsafe { &*feature(features, LV2_URID__map)?.cast::<LV2_URID_Map>() };
    // SAFETY: The host owns the mapper and the URI is NUL-terminated.
    let id = unsafe { mapper.map?(mapper.handle, uri.as_ptr()) };
    (id != 0).then_some(id)
}

/// Borrow the same-process plug-in instance while creating an editor.
///
/// # Safety
/// As for [feature]. The selected plug-in's instance-access feature must point
/// to a `T` valid for a shared borrow through `'a`. Only use this for the URI
/// and concrete implementation that created that instance.
pub unsafe fn instance<'a, T>(features: *const *const LV2_Feature) -> Option<&'a T> {
    // SAFETY: The caller identified the instance type and bounded the lifetime.
    Some(unsafe { &*feature(features, LV2_INSTANCE_ACCESS_URI)?.cast::<T>() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        ffi::c_char,
        ptr::{null, null_mut},
    };

    #[test]
    fn feature_search_stops_at_null_and_never_returns_a_null_payload() {
        let number = 17_u32;
        let missing = LV2_Feature {
            URI: c"urn:missing".as_ptr(),
            data: null_mut(),
        };
        let entry = LV2_Feature {
            URI: LV2_INSTANCE_ACCESS_URI.as_ptr().cast(),
            data: (&raw const number).cast_mut().cast(),
        };
        let list = [&raw const missing, &raw const entry, null()];
        // SAFETY: All local fixtures and the shared u32 outlive these calls.
        unsafe {
            assert!(feature(null(), b"").is_none());
            assert!(feature(list.as_ptr(), b"urn:missing\0").is_none());
            assert!(map(list.as_ptr(), c"urn:audio").is_none());
            assert_eq!(instance::<u32>(list.as_ptr()), Some(&17));
        }
    }

    #[test]
    fn urids_are_supplied_by_the_host() {
        unsafe extern "C" fn lookup(_: *mut c_void, name: *const c_char) -> u32 {
            // SAFETY: The map helper supplies a C string for the call.
            if unsafe { CStr::from_ptr(name) } == c"urn:audio" {
                81
            } else {
                0
            }
        }
        let mut mapper = LV2_URID_Map {
            handle: null_mut(),
            map: Some(lookup),
        };
        let entry = LV2_Feature {
            URI: LV2_URID__map.as_ptr().cast(),
            data: (&raw mut mapper).cast(),
        };
        let list = [&raw const entry, null()];
        // SAFETY: The callback and feature table are live until return.
        unsafe {
            assert_eq!(map(list.as_ptr(), c"urn:audio"), Some(81));
            assert_eq!(map(list.as_ptr(), c"urn:other"), None);
        }
    }
}
