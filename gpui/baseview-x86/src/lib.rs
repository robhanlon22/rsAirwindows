//! Baseview's Win32 and X11 backends with pointer-width fixes for 32-bit hosts.
//! See the package README for the upstream revision and patch details.
#![cfg(all(target_arch = "x86", any(windows, target_os = "linux")))]

include!("upstream/lib.rs");
