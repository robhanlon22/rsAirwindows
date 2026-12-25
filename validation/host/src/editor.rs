//! AppKit fixtures shared by the three packaged editor checks.
use airwindows_dsp::Metadata;
use objc2::{
    MainThreadMarker, MainThreadOnly,
    rc::{Retained, autoreleasepool},
};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSEvent, NSEventModifierFlags, NSEventType, NSView,
    NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSDate, NSPoint, NSRect, NSRunLoop, NSSize};
use std::{error::Error, ffi::c_void, ptr::NonNull};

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

pub(crate) struct HostWindow {
    window: Retained<NSWindow>,
    parent: Retained<NSView>,
}

impl HostWindow {
    pub(crate) fn new(size: NSSize, view: Option<&NSView>) -> Self {
        let marker = MainThreadMarker::new().expect("main thread");
        // SAFETY: The test owns this window and retains it through teardown.
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(marker),
                NSRect::new(NSPoint::ZERO, size),
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                false,
            );
            window.setReleasedWhenClosed(false);
            window
        };
        if let Some(view) = view {
            window.setContentView(Some(view));
        }
        let parent = window.contentView().expect("content view");
        window.orderBack(None);
        Self { window, parent }
    }

    pub(crate) fn handle(&self) -> *mut c_void {
        NonNull::from(&*self.parent).cast().as_ptr()
    }

    pub(crate) fn resize(&self, width: u32, height: u32) {
        self.window
            .setContentSize(NSSize::new(f64::from(width), f64::from(height)));
    }

    pub(crate) fn pump(&self) {
        self.window.displayIfNeeded();
        NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.09));
    }

    pub(crate) fn child(&self, visible: bool) -> Retained<NSView> {
        self.pump();
        assert_eq!(self.parent.subviews().len(), 1);
        let view = self.parent.subviews().firstObject().expect("child");
        assert_eq!(!view.isHidden(), visible);
        assert_eq!(view.frame(), self.parent.bounds());
        assert_eq!(view.layer().expect("Metal backing").frame(), view.bounds());
        view
    }

    pub(crate) fn detached(&self) {
        self.pump();
        assert!(self.parent.subviews().is_empty());
    }

    pub(crate) fn fader(&self) {
        let view = self.child(true);
        let x = self.parent.bounds().size.width - 65.;
        // All consoles put the fader in the final strip. Use the lower
        // part of its track, avoiding its center and double-click reset.
        for (kind, y) in [
            (NSEventType::MouseMoved, 70.),
            (NSEventType::LeftMouseDown, 70.),
            (NSEventType::LeftMouseDragged, 85.),
            (NSEventType::LeftMouseUp, 85.),
        ] {
            let event=NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                kind,NSPoint::new(x,y),NSEventModifierFlags::empty(),0.,self.window.windowNumber(),None,0,1,0.
            ).expect("local mouse event");
            match kind {
                NSEventType::MouseMoved => view.mouseMoved(&event),
                NSEventType::LeftMouseDown => view.mouseDown(&event),
                NSEventType::LeftMouseDragged => view.mouseDragged(&event),
                _ => view.mouseUp(&event),
            }
        }
    }
}

impl Drop for HostWindow {
    fn drop(&mut self) {
        self.window.setContentView(None);
        self.window.close();
    }
}
