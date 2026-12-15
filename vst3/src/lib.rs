//! Each standalone Mac bundle exports one processor and its controller.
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

use std::ffi::{c_char, c_void};
use std::ptr;

use airwindows_dsp::{Descriptor, VENDOR};
#[doc(hidden)]
pub use vst3::Steinberg::IPluginFactory;
use vst3::Steinberg::{
    FIDString, FUnknown, IPluginFactory2, IPluginFactory2Trait, IPluginFactoryTrait, PClassInfo,
    PClassInfo_, PClassInfo2, PFactoryInfo, TUID, Vst::TChar, kInvalidArgument, kNoInterface,
    kResultOk, tresult,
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
    fn id(self, desc: &Descriptor) -> TUID {
        let mut id = match self {
            Self::Processor => *b"rs____.audioProc",
            Self::Controller => *b"rs____.paramCtrl",
        };
        // Descriptor construction verifies the six-byte rs-prefixed fourCC.
        id[..6].copy_from_slice(desc.id.as_bytes());
        id.map(|b| b as c_char)
    }
}

struct Factory {
    desc: &'static Descriptor,
}

impl Class for Factory {
    type Interfaces = (IPluginFactory2,);
}

impl Factory {
    fn class_info(&self, index: i32) -> Option<PClassInfo> {
        let (role, category) = match index {
            0 => (Role::Processor, COMPONENT),
            1 => (Role::Controller, CONTROLLER),
            _ => return None,
        };
        Some(PClassInfo {
            cid: role.id(self.desc),
            name: ascii(&self.desc.plugin_name()),
            category: ascii(category),
            cardinality: PClassInfo_::ClassCardinality_::kManyInstances as i32,
        })
    }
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
        let Some(class) = self.class_info(index) else {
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
            ComWrapper::new(Processor::new(self.desc)).to_com_ptr::<FUnknown>()
        } else if class == Role::Controller.id(self.desc) {
            ComWrapper::new(Controller::new(self.desc)).to_com_ptr::<FUnknown>()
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
        let Some(class) = self.class_info(index) else {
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
            version: ascii(env!("CARGO_PKG_VERSION")),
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
    ($descriptor:path) => {
        // SAFETY: The three symbols below uniquely implement the VST3 macOS
        // module ABI in this bundle. No entry point borrows the bundle handle.
        #[unsafe(export_name = "bundleEntry")]
        extern "system" fn bundle_entry(_bundle: *mut ::core::ffi::c_void) -> bool {
            true
        }

        // SAFETY: See bundle_entry.
        #[unsafe(export_name = "bundleExit")]
        extern "system" fn bundle_exit() -> bool {
            true
        }

        // SAFETY: See bundle_entry. The caller owns the returned reference.
        #[unsafe(export_name = "GetPluginFactory")]
        extern "system" fn get_plugin_factory() -> *mut $crate::IPluginFactory {
            $crate::factory(&$descriptor)
        }
    };
}

#[doc(hidden)]
#[must_use = "the host must release the returned factory reference"]
pub fn factory(desc: &'static Descriptor) -> *mut IPluginFactory {
    ComWrapper::new(Factory { desc })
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
            let factory = Factory { desc };
            assert!(factory.class_info(-1).is_none());
            assert!(factory.class_info(2).is_none());
            for (index, role) in [(0, Role::Processor), (1, Role::Controller)] {
                let info = factory
                    .class_info(index)
                    .expect("every effect must expose both VST3 classes");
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
            assert_eq!(desc.id.len(), 6, "{}", desc.name);
            for role in [Role::Processor, Role::Controller] {
                let id = role.id(desc).map(|c| c as u8);
                assert!(id.starts_with(b"rs"));
                assert!(id.starts_with(desc.id.as_bytes()), "{}", desc.name);
                assert!(ids.insert(id), "duplicate class for {}", desc.name);
            }
        }
    }
}
