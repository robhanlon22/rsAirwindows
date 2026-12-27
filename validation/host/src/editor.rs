//! AppKit fixtures shared by the three packaged editor checks.
use airwindows_dsp::Metadata;
use objc2::{MainThreadMarker, rc::autoreleasepool};
use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSView};
use objc2_foundation::{NSDate, NSPoint, NSRunLoop};
use std::error::Error;

pub(crate) type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Exercise a trusted local console bundle in the macOS validation hosts.
/// Set `RSAIRWINDOWS_BUNDLES` to a package directory. Call on the main thread.
///
/// # Errors
/// Returns a native load or initialization error.
///
/// # Panics
/// Fails on unexpected editor behavior or a missing host interface.
pub fn check_console_views(desc: &Metadata) -> Result<()> {
    let marker = MainThreadMarker::new().ok_or("expected the AppKit main thread")?;
    let app = NSApplication::sharedApplication(marker);
    app.finishLaunching();
    autoreleasepool(|_| {
        println!("{}  CLAP", desc.name);
        crate::clap::check_view(desc)?;
        println!("{}  AU", desc.name);
        crate::au::check_view(desc)?;
        println!("{}  VST3", desc.name);
        crate::vst::check_view(desc)?;
        Ok(())
    })
}

pub(crate) fn hidden(parent: &NSView) {
    NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.09));
    let children = parent.subviews();
    assert_eq!(children.len(), 1);
    let child = children.firstObject().expect("child");
    assert!(child.isHidden());
    assert_eq!(child.frame(), parent.bounds());
    assert_eq!(
        child.layer().expect("Metal backing").frame(),
        child.bounds()
    );
}

pub(crate) fn fader(parent: &NSView) {
    let view = parent.subviews().firstObject().expect("child");
    let x = parent.bounds().size.width - 29.;
    // All portrait desks put the fader in the bottom-right block. Use the lower
    // part of its track, avoiding its center and double-click reset.
    for (kind, y) in [
        (NSEventType::MouseMoved, 35.),
        (NSEventType::LeftMouseDown, 35.),
        (NSEventType::LeftMouseDragged, 50.),
        (NSEventType::LeftMouseUp, 50.),
    ] {
        let event=NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                kind,NSPoint::new(x,y),NSEventModifierFlags::empty(),0.,parent.window().expect("live host").windowNumber(),None,0,1,0.
            ).expect("local mouse event");
        match kind {
            NSEventType::MouseMoved => view.mouseMoved(&event),
            NSEventType::LeftMouseDown => view.mouseDown(&event),
            NSEventType::LeftMouseDragged => view.mouseDragged(&event),
            _ => view.mouseUp(&event),
        }
    }
}
