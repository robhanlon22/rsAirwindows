//! The containing app makes the extension discoverable by macOS. Audio
//! runs in the Audio Unit host, so this process needs no audio devices.
#![forbid(unsafe_code)]

#[cfg(target_os = "macos")]
fn main() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSAlert, NSAlertSecondButtonReturn, NSApplication, NSWorkspace};
    use objc2_foundation::{NSString, NSURL};

    let main = MainThreadMarker::new().expect("AppKit main thread");
    let app = NSApplication::sharedApplication(main);
    app.finishLaunching();

    let alert = NSAlert::new(main);
    alert.setMessageText(&NSString::from_str("rsAirwindows Audio Units"));
    alert.setInformativeText(&NSString::from_str(&format!(
        "Keep this app in Applications. Open your audio host and look for the {} individual effects under rsAirwindows in the Audio Units menu. If the host was already running, restart it or rescan plug-ins.",
        airwindows_catalog::CATALOG.len()
    )));
    alert.addButtonWithTitle(&NSString::from_str("Done"));
    alert.addButtonWithTitle(&NSString::from_str("Open Manual"));
    if alert.runModal() == NSAlertSecondButtonReturn
        && let Some(url) = NSURL::URLWithString(&NSString::from_str(
            "https://robhanlon22.github.io/rsAirwindows/",
        ))
    {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}
