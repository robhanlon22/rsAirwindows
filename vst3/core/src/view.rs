//! VST3 parent identifiers and handles. Each editor owns its attachment lifetime.
use raw_window_handle::RawWindowHandle;
use std::ffi::{CStr, c_void};
use vst3::Steinberg::{FIDString, kResultFalse, kResultOk, tresult};

#[cfg(target_os = "macos")]
const PLATFORM: &CStr = c"NSView";
#[cfg(windows)]
const PLATFORM: &CStr = c"HWND";
#[cfg(target_os = "linux")]
const PLATFORM: &CStr = c"X11EmbedWindowID";

/// Answer `IPlugView::isPlatformTypeSupported` for this native editor.
///
/// # Safety
/// A non-null `platform` must point to a readable, NUL-terminated string.
#[must_use]
pub unsafe fn supports_platform(platform: FIDString) -> tresult {
    // SAFETY: Non-null identifiers are terminated strings by contract.
    if !platform.is_null() && unsafe { CStr::from_ptr(platform) } == PLATFORM {
        kResultOk
    } else {
        kResultFalse
    }
}

/// Convert a non-null VST3 parent after checking its platform identifier.
/// The caller must keep the host parent alive while borrowing the handle.
#[must_use]
pub fn raw_parent(parent: *mut c_void) -> Option<RawWindowHandle> {
    let parent = std::ptr::NonNull::new(parent)?;
    #[cfg(target_os = "macos")]
    return Some(raw_window_handle::AppKitWindowHandle::new(parent).into());
    #[cfg(windows)]
    return Some(
        raw_window_handle::Win32WindowHandle::new(std::num::NonZeroIsize::new(
            parent.as_ptr() as isize
        )?)
        .into(),
    );
    #[cfg(target_os = "linux")]
    return Some(raw_window_handle::XlibWindowHandle::new(parent.as_ptr() as _).into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_native_parent_identifiers_are_accepted() {
        // SAFETY: The identifiers are static terminated strings or null.
        unsafe {
            assert_eq!(supports_platform(PLATFORM.as_ptr()), kResultOk);
            assert_eq!(supports_platform(c"unknown".as_ptr()), kResultFalse);
            assert_eq!(supports_platform(std::ptr::null()), kResultFalse);
        }
        assert!(raw_parent(std::ptr::null_mut()).is_none());
        let parent = std::ptr::dangling_mut();
        let handle = raw_parent(parent).expect("non-null parent");
        #[cfg(target_os = "macos")]
        assert!(matches!(handle, RawWindowHandle::AppKit(h) if h.ns_view.as_ptr() == parent));
        #[cfg(windows)]
        assert!(matches!(handle, RawWindowHandle::Win32(h) if h.hwnd.get() == parent as isize));
        #[cfg(target_os = "linux")]
        assert!(matches!(handle, RawWindowHandle::Xlib(h) if h.window == parent as _));
    }
}
