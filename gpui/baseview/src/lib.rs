//! Baseview's Win32 and X11 backends with focus and pointer-width fixes.
//! See the package README for the upstream revision and patch details.
#![cfg(any(target_os = "linux", all(windows, target_arch = "x86")))]

include!("upstream/lib.rs");
