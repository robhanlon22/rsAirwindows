//! Native AUv3 support for one planar input bus and one output bus.
//!
//! The product owns its Objective-C class, controls, lifecycle and DSP.
//! The render callback only sees borrowed slices and time-limited events.
//! Nothing in the render path allocates, waits or sends Objective-C messages.
#![cfg(target_os = "macos")]

mod buses;
mod events;
mod render;
pub mod state;
pub use buses::Busses;
pub use events::{Automation, Events};
pub use render::{Buffers, Internal, RenderBlock, Request};

use objc2::rc::Retained;
use objc2_audio_toolbox::AUAudioUnitPreset;
use objc2_foundation::{NSError, NSString};

/// Start the extension after registering its principal class.
///
/// # Panics
/// If an OS process argument contains an interior NUL.
pub fn extension_main() -> ! {
    use std::{
        ffi::{CString, c_char},
        os::unix::ffi::OsStrExt,
        ptr,
    };
    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {
        fn NSExtensionMain(argc: i32, argv: *mut *mut c_char) -> i32;
    }

    let strings: Vec<_> = std::env::args_os()
        .map(|arg| CString::new(arg.as_bytes()).expect("process arguments cannot contain NUL"))
        .collect();
    let mut argv: Vec<_> = strings.iter().map(|s| s.as_ptr().cast_mut()).collect();
    argv.push(ptr::null_mut());
    // SAFETY: Backing strings and null-terminated argv live through exit.
    let code = unsafe { NSExtensionMain(strings.len() as i32, argv.as_mut_ptr()) };
    std::process::exit(code);
}

/// Return a +0 OSStatus error to a host that requested one.
///
/// # Safety
/// The slot must be null or a live, writable NSError out-parameter.
pub unsafe fn fail(slot: *mut *mut NSError, code: i32) {
    if !slot.is_null() {
        // SAFETY: The caller supplied the slot. The host receives an autoreleased error.
        unsafe {
            let error = NSError::errorWithDomain_code_userInfo(
                &NSString::from_str("NSOSStatusErrorDomain"),
                code as isize,
                None,
            );
            slot.write(Retained::autorelease_return(error));
        }
    }
}

/// Create a named factory preset with the product’s stable program number.
pub fn preset(number: isize, name: &str) -> Retained<AUAudioUnitPreset> {
    // SAFETY: Set both properties on a fresh preset before publishing it.
    unsafe {
        let preset = AUAudioUnitPreset::new();
        preset.setNumber(number);
        preset.setName(&NSString::from_str(name));
        preset
    }
}
