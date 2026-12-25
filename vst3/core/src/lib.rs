//! VST3 automation, native parent handles, class identity and COM factories.
//! Product implementations retain their own parameter, audio and view logic.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

pub mod automation;
pub mod view;

use std::ffi::{c_char, c_void};
use std::ptr;

#[doc(hidden)]
pub use vst3::Steinberg::IPluginFactory;
use vst3::Steinberg::{
    FIDString, FUnknown, IPluginFactory2, IPluginFactory2Trait, IPluginFactoryTrait, PClassInfo,
    PClassInfo_, PClassInfo2, PFactoryInfo, TUID, Vst::TChar, int32, kInvalidArgument,
    kNoInterface, kResultOk, tresult,
};
use vst3::com_scrape_types::{Guid, Unknown};
use vst3::{Class, ComPtr, ComWrapper};

/// Copy ASCII into a fixed-size, NUL-terminated SDK field.
#[must_use]
pub fn ascii<const N: usize>(s: &str) -> [c_char; N] {
    let mut out = [0; N];
    for (c, b) in out.iter_mut().take(N.saturating_sub(1)).zip(s.bytes()) {
        *c = b as c_char;
    }
    out
}

/// Encode complete UTF-16 characters, leaving space for the SDK terminator.
#[must_use]
pub fn wide<const N: usize>(s: &str) -> [TChar; N] {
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

/// Part of the VST3 class identity, independent of catalog order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Role {
    /// The audio component, also the editor in single-component products.
    Processor,
    /// Optional independent edit controller.
    Controller,
}

impl Role {
    /// Stable state identifier in big-endian order on every platform.
    #[must_use]
    pub fn bytes(self, key: [u8; 8]) -> [u8; 16] {
        let role = match self {
            Self::Processor => b"rsAWproc",
            Self::Controller => b"rsAWctrl",
        };
        let mut id = [0; 16];
        id[..8].copy_from_slice(role);
        id[8..].copy_from_slice(&key);
        id
    }

    /// Native SDK class ID, including the platform-specific GUID order.
    #[must_use]
    pub const fn id(self, key: [u8; 8]) -> TUID {
        // Keep one canonical identity in saved state. The VST3 SDK encodes
        // the first three GUID fields in little-endian order on Windows.
        let marker = match self {
            Self::Processor => u32::from_be_bytes(*b"proc"),
            Self::Controller => u32::from_be_bytes(*b"ctrl"),
        };
        let key = u64::from_be_bytes(key);
        vst3::uid(
            u32::from_be_bytes(*b"rsAW"),
            marker,
            (key >> 32) as u32,
            key as u32,
        )
    }
}

/// Borrowed product fields are copied into fixed-width SDK records at factory creation.
#[derive(Clone, Copy, Debug)]
pub struct Product<'a> {
    /// Stable, big-endian product key.
    pub key: [u8; 8],
    /// Host-visible name.
    pub name: &'a str,
    /// Display vendor.
    pub vendor: &'a str,
    /// Product website.
    pub url: &'a str,
    /// Version of the calling plug-in.
    pub version: &'a str,
    /// Pipe-separated SDK subcategories for the audio class.
    pub subcategories: &'a str,
}

impl Product<'_> {
    /// Create one class which implements the component and controller interfaces.
    #[must_use = "the host must release the returned factory reference"]
    pub fn single(
        self,
        component: impl Fn() -> Option<ComPtr<FUnknown>> + Send + Sync + 'static,
    ) -> *mut IPluginFactory {
        self.factory(None, move |_| component())
    }

    /// Create a processor class and an independent controller class, in that order.
    #[must_use = "the host must release the returned factory reference"]
    pub fn split(
        self,
        processor: impl Fn() -> Option<ComPtr<FUnknown>> + Send + Sync + 'static,
        controller: impl Fn() -> Option<ComPtr<FUnknown>> + Send + Sync + 'static,
    ) -> *mut IPluginFactory {
        self.factory(Some(self.class(Role::Controller)), move |role| match role {
            Role::Processor => processor(),
            Role::Controller => controller(),
        })
    }

    fn class(&self, role: Role) -> PClassInfo2 {
        let (category, subcategories) = match role {
            Role::Processor => ("Audio Module Class", self.subcategories),
            Role::Controller => ("Component Controller Class", ""),
        };
        PClassInfo2 {
            cid: role.id(self.key),
            cardinality: PClassInfo_::ClassCardinality_::kManyInstances as int32,
            category: ascii(category),
            name: ascii(self.name),
            classFlags: 0,
            subCategories: ascii(subcategories),
            vendor: ascii(self.vendor),
            version: ascii(self.version),
            sdkVersion: ascii("VST 3.8.0"),
        }
    }

    fn factory(
        &self,
        controller: Option<PClassInfo2>,
        make: impl Fn(Role) -> Option<ComPtr<FUnknown>> + Send + Sync + 'static,
    ) -> *mut IPluginFactory {
        let factory = Factory {
            info: PFactoryInfo {
                vendor: ascii(self.vendor),
                url: ascii(self.url),
                email: ascii(""),
                flags: 0,
            },
            processor: self.class(Role::Processor),
            controller,
            make,
        };
        ComWrapper::new(factory)
            .to_com_ptr::<IPluginFactory>()
            .map_or(ptr::null_mut(), ComPtr::into_raw)
    }
}

struct Factory<F> {
    info: PFactoryInfo,
    processor: PClassInfo2,
    controller: Option<PClassInfo2>,
    make: F,
}

impl<F: 'static> Class for Factory<F> {
    type Interfaces = (IPluginFactory2,);
}

impl<F> Factory<F> {
    fn class(&self, index: i32) -> Option<&PClassInfo2> {
        match index {
            0 => Some(&self.processor),
            1 => self.controller.as_ref(),
            _ => None,
        }
    }
}

impl<F: Fn(Role) -> Option<ComPtr<FUnknown>> + 'static> IPluginFactoryTrait for Factory<F> {
    unsafe fn getFactoryInfo(&self, info: *mut PFactoryInfo) -> tresult {
        if info.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: VST3 provides writable output storage, which may be uninitialized.
        unsafe { info.write(self.info) };
        kResultOk
    }
    unsafe fn countClasses(&self) -> i32 {
        1 + i32::from(self.controller.is_some())
    }
    unsafe fn getClassInfo(&self, index: i32, info: *mut PClassInfo) -> tresult {
        let Some(class) = self.class(index) else {
            return kInvalidArgument;
        };
        if info.is_null() {
            return kInvalidArgument;
        }
        let basic = PClassInfo {
            cid: class.cid,
            cardinality: class.cardinality,
            category: class.category,
            name: class.name,
        };
        // SAFETY: The SDK provides space for a single PClassInfo.
        unsafe { info.write(basic) };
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
        let role = if class == self.processor.cid {
            Role::Processor
        } else if self
            .controller
            .as_ref()
            .is_some_and(|info| info.cid == class)
        {
            Role::Controller
        } else {
            return kNoInterface;
        };
        let Some(instance) = (self.make)(role) else {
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

impl<F: Fn(Role) -> Option<ComPtr<FUnknown>> + 'static> IPluginFactory2Trait for Factory<F> {
    unsafe fn getClassInfo2(&self, index: i32, info: *mut PClassInfo2) -> tresult {
        let Some(class) = self.class(index) else {
            return kInvalidArgument;
        };
        if info.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: The SDK provides space for a single PClassInfo2.
        unsafe { info.write(*class) };
        kResultOk
    }
}

/// Export the VST3 module entry points once for the provided factory function.
#[macro_export]
macro_rules! export {
    ($factory:expr) => {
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
            ($factory)()
        }
    };
}
