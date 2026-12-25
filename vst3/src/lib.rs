//! Each standalone VST3 module exports one processor and its controller.
//!
//! The vst3 crate declares the host ABI methods unsafe. At each entry the caller
//! owns the COM interfaces and the input/output storage for the call.
//! Setup controls retain COM references for UI callbacks until disconnection
//! or termination. Internal audio buffers, state and DSP are safe Rust.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

mod controller;
mod engine;
mod processor;
mod setup;
mod state;
mod view;

use std::ffi::{c_char, c_void};
use std::ptr;

use airwindows_dsp::{Descriptor, Metadata, VENDOR};
#[doc(hidden)]
pub use vst3::Steinberg::IPluginFactory;
use vst3::Steinberg::{
    FIDString, FUnknown, IPluginFactory2, IPluginFactory2Trait, IPluginFactoryTrait, PClassInfo,
    PClassInfo_, PClassInfo2, PFactoryInfo, TUID, Vst::TChar, int32, kInvalidArgument,
    kNoInterface, kResultOk, tresult,
};
use vst3::com_scrape_types::{Guid, Unknown};
use vst3::{Class, ComPtr, ComWrapper};

use controller::Controller;
use processor::Processor;

const COMPONENT: &str = "Audio Module Class";
const CONTROLLER: &str = "Component Controller Class";

fn ascii<const N: usize>(s: &str) -> [c_char; N] {
    let mut out = [0; N];
    for (c, b) in out.iter_mut().take(N.saturating_sub(1)).zip(s.bytes()) {
        *c = b as c_char;
    }
    out
}

fn wide<const N: usize>(s: &str) -> [TChar; N] {
    let mut out = [0; N];
    let mut used = 0;
    for ch in s.chars() {
        if used + ch.len_utf16() >= N {
            break;
        }
        used += ch.encode_utf16(&mut out[used..]).len();
    }
    out
}

/// Each VST3 effect has two classes, with stable IDs independent of its catalog position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Processor,
    Controller,
}

impl Role {
    fn bytes(self, desc: &Metadata) -> [u8; 16] {
        let role = match self {
            Self::Processor => b"rsAWproc",
            Self::Controller => b"rsAWctrl",
        };
        let mut id = [0; 16];
        id[..8].copy_from_slice(role);
        id[8..].copy_from_slice(&desc.key);
        id
    }

    fn id(self, desc: &Metadata) -> TUID {
        // Keep one canonical identity in saved state. The VST3 SDK encodes
        // the first three GUID fields in little-endian order on Windows.
        let bytes = self.bytes(desc);
        let (words, _) = bytes.as_chunks::<4>();
        let word = |index: usize| u32::from_be_bytes(words[index]);
        vst3::uid(word(0), word(1), word(2), word(3))
    }
}

struct Factory {
    editor: Option<airwindows_panel::Factory>,
    desc: &'static Descriptor,
}

impl Class for Factory {
    type Interfaces = (IPluginFactory2,);
}

fn class_info(desc: &Metadata, index: i32) -> Option<PClassInfo> {
    let (role, category) = match index {
        0 => (Role::Processor, COMPONENT),
        1 => (Role::Controller, CONTROLLER),
        _ => return None,
    };
    Some(PClassInfo {
        cid: role.id(desc),
        name: ascii(&desc.plugin_name()),
        category: ascii(category),
        cardinality: PClassInfo_::ClassCardinality_::kManyInstances as int32,
    })
}

impl IPluginFactoryTrait for Factory {
    unsafe fn getFactoryInfo(&self, info: *mut PFactoryInfo) -> tresult {
        if info.is_null() {
            return kInvalidArgument;
        }
        let factory = PFactoryInfo {
            vendor: ascii(VENDOR),
            url: ascii("https://www.airwindows.com/"),
            email: ascii(""),
            flags: 0,
        };
        // SAFETY: VST3 provides writable (possibly uninitialized) output storage.
        unsafe { info.write(factory) };
        kResultOk
    }

    unsafe fn countClasses(&self) -> i32 {
        2
    }

    unsafe fn getClassInfo(&self, index: i32, info: *mut PClassInfo) -> tresult {
        let Some(class) = class_info(self.desc, index) else {
            return kInvalidArgument;
        };
        if info.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: VST3 provides storage for one PClassInfo.
        unsafe { info.write(class) };
        kResultOk
    }

    unsafe fn createInstance(
        &self,
        class: FIDString,
        iid: FIDString,
        out: *mut *mut c_void,
    ) -> tresult {
        if out.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: On failure the host must receive a null object pointer.
        unsafe { out.write(ptr::null_mut()) };
        if class.is_null() || iid.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: Both IDs are initialized 16-byte arrays, despite the ABI's
        // C-string pointer types. TUID and Guid have byte alignment.
        let (class, iid) = unsafe { (class.cast::<TUID>().read(), iid.cast::<Guid>().read()) };
        let instance = if class == Role::Processor.id(self.desc) {
            ComWrapper::new(Processor::with_editor(self.desc, self.editor)).to_com_ptr::<FUnknown>()
        } else if class == Role::Controller.id(self.desc) {
            ComWrapper::new(Controller::with_editor(self.desc, self.editor))
                .to_com_ptr::<FUnknown>()
        } else {
            return kNoInterface;
        };
        let Some(instance) = instance else {
            return kNoInterface;
        };
        // SAFETY: The wrapper owns a live FUnknown through the call.
        // Querying the requested interface retains an independent reference.
        let interface = unsafe { FUnknown::query_interface(instance.as_ptr(), &iid) };
        let Some(interface) = interface else {
            return kNoInterface;
        };
        // SAFETY: The caller provides a writable slot and takes ownership
        // of the retained reference only when the operation succeeds.
        unsafe { out.write(interface) };
        kResultOk
    }
}

impl IPluginFactory2Trait for Factory {
    unsafe fn getClassInfo2(&self, index: i32, info: *mut PClassInfo2) -> tresult {
        let Some(class) = class_info(self.desc, index) else {
            return kInvalidArgument;
        };
        if info.is_null() {
            return kInvalidArgument;
        }
        let details = PClassInfo2 {
            cid: class.cid,
            cardinality: class.cardinality,
            category: class.category,
            name: class.name,
            classFlags: 0,
            subCategories: ascii(if index == 0 { "Fx" } else { "" }),
            vendor: ascii(VENDOR),
            version: ascii(env!("CARGO_PKG_VERSION_MAJOR")),
            sdkVersion: ascii("VST 3.8.0"),
        };
        // SAFETY: VST3 provides storage for one PClassInfo2.
        unsafe { info.write(details) };
        kResultOk
    }
}

/// Export the VST3 module entry points for a single processor and controller.
#[macro_export]
macro_rules! export {
    ($descriptor:path $(, $editor:path)?) => {
        // SAFETY: Each module exports one set of VST3 entry points for
        // the native ABI. No entry point borrows the module handle.
        #[cfg_attr(target_os = "macos", unsafe(export_name = "bundleEntry"))]
        #[cfg_attr(target_os = "linux", unsafe(export_name = "ModuleEntry"))]
        #[cfg_attr(windows, unsafe(export_name = "InitDll"))]
        extern "system" fn bundle_entry(
            #[cfg(not(windows))] _handle: *mut ::core::ffi::c_void,
        ) -> bool {
            true
        }

        // SAFETY: See bundle_entry.
        #[cfg_attr(target_os = "macos", unsafe(export_name = "bundleExit"))]
        #[cfg_attr(target_os = "linux", unsafe(export_name = "ModuleExit"))]
        #[cfg_attr(windows, unsafe(export_name = "ExitDll"))]
        extern "system" fn bundle_exit() -> bool {
            true
        }

        // SAFETY: See bundle_entry. The caller owns the returned reference.
        #[unsafe(export_name = "GetPluginFactory")]
        extern "system" fn get_plugin_factory() -> *mut $crate::IPluginFactory {
            $crate::factory_with_editor(&$descriptor, None$(.or(Some($editor)))?)
        }
    };
}

#[doc(hidden)]
#[must_use = "the host must release the returned factory reference"]
pub fn factory(desc: &'static Descriptor) -> *mut IPluginFactory {
    factory_with_editor(desc, None)
}

#[doc(hidden)]
pub fn factory_with_editor(
    desc: &'static Descriptor,
    editor: Option<airwindows_panel::Factory>,
) -> *mut IPluginFactory {
    ComWrapper::new(Factory { editor, desc })
        .to_com_ptr::<IPluginFactory>()
        .map_or(ptr::null_mut(), ComPtr::into_raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_catalog::CATALOG;

    #[test]
    fn wide_strings_preserve_whole_utf16_characters_before_the_terminator() {
        let s = "A\u{1d11e}";
        assert_eq!(wide::<3>(s), [0x41, 0, 0]);
        assert_eq!(wide::<4>(s), [0x41, 0xd834, 0xdd1e, 0]);
    }

    #[test]
    fn factory_indices_match_class_ids_and_exclude_out_of_range_values() {
        for desc in CATALOG {
            assert!(class_info(desc, -1).is_none());
            assert!(class_info(desc, 2).is_none());
            for (index, role) in [(0, Role::Processor), (1, Role::Controller)] {
                let info =
                    class_info(desc, index).expect("every effect must expose both VST3 classes");
                assert_eq!(info.cid, role.id(desc), "{} {role:?}", desc.name);
                let name = format!("rs{}", desc.name);
                assert!(name.len() < info.name.len());
                assert_eq!(info.name, ascii(&name), "{name} {role:?}");
            }
        }
    }

    #[test]
    fn stable_prefix_and_unique_classes() {
        let mut ids = std::collections::HashSet::new();
        for desc in CATALOG {
            for role in [Role::Processor, Role::Controller] {
                let id = role.bytes(desc);
                assert!(id.starts_with(b"rs"));
                assert_eq!(id[8..], desc.key, "{}", desc.name);
                assert!(ids.insert(id), "duplicate class for {}", desc.name);
            }
        }
    }
}
