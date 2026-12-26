//! The suite's macOS Audio Unit app extension.
#[cfg(target_os = "macos")]
fn main() {
    airwindows_auv3::register();
    airwindows_auv3_core::extension_main()
}

#[cfg(not(target_os = "macos"))]
fn main() {}
