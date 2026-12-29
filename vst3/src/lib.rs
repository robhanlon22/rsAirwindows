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

use airwindows_dsp::{Descriptor, Metadata, VENDOR};
#[doc(hidden)]
pub use airwindows_vst3_core::{IPluginFactory, export as export_factory};
use airwindows_vst3_core::{Product, Role, wide};
use controller::Controller;
use processor::Processor;
use vst3::ComWrapper;

/// Export the standalone VST3 module with an optional console editor.
#[macro_export]
macro_rules! export {
    ($descriptor:path $(, $editor:path)?) => {
        $crate::export_factory!(|| $crate::factory_with_editor(&$descriptor, None$(.or(Some($editor)))?));
    };
}

fn product<'a>(desc: &Metadata, name: &'a str) -> Product<'a> {
    Product {
        key: desc.key,
        name,
        vendor: VENDOR,
        url: "https://www.airwindows.com/",
        version: desc.version,
        subcategories: "Fx",
    }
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
    product(desc, &desc.plugin_name()).split(
        move || ComWrapper::new(Processor::with_editor(desc, editor)).to_com_ptr(),
        move || ComWrapper::new(Controller::with_editor(desc, editor)).to_com_ptr(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_vst3_core::ascii;
    use vst3::ComPtr;
    use vst3::Steinberg::{IPluginFactoryTrait, PClassInfo, kResultOk};

    fn class_info(desc: &airwindows_dsp::Metadata, index: i32) -> Option<PClassInfo> {
        let raw = product(desc, &desc.plugin_name()).split(|| None, || None);
        // SAFETY: The freshly created factory owns one reference.
        let factory = unsafe { ComPtr::from_raw(raw) }.expect("factory");
        let mut slot = std::mem::MaybeUninit::uninit();
        // SAFETY: Storage for one result is live until the call completes.
        if unsafe { factory.getClassInfo(index, slot.as_mut_ptr()) } == kResultOk {
            // SAFETY: A successful query initialized the class info.
            Some(unsafe { slot.assume_init() })
        } else {
            None
        }
    }
    use airwindows_catalog::CATALOG;

    #[test]
    fn product_uses_the_effect_release() {
        let desc = Metadata::stereo("Example", &[]).with_version("513", "3", "4");
        assert_eq!(product(&desc, &desc.plugin_name()).version, "513");
    }

    #[test]
    fn factory_indices_match_class_ids_and_exclude_out_of_range_values() {
        for desc in CATALOG {
            assert!(class_info(desc, -1).is_none());
            assert!(class_info(desc, 2).is_none());
            for (index, role) in [(0, Role::Processor), (1, Role::Controller)] {
                let info =
                    class_info(desc, index).expect("every effect must expose both VST3 classes");
                assert_eq!(info.cid, role.id(desc.key), "{} {role:?}", desc.name);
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
                let id = role.bytes(desc.key);
                assert!(id.starts_with(b"rs"));
                assert_eq!(id[8..], desc.key, "{}", desc.name);
                assert!(ids.insert(id), "duplicate class for {}", desc.name);
            }
        }
    }
}
