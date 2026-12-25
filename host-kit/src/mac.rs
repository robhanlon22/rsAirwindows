//! Minimal parent for native editor attachment. All AppKit calls run on the main thread.
use anyhow::{Context, Result, ensure};
use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{NSApplication, NSBackingStoreType, NSView, NSWindow, NSWindowStyleMask};
use objc2_foundation::{NSDate, NSPoint, NSRect, NSRunLoop, NSSize};
use objc2_quartz_core::CALayer;
use std::{ffi::c_void, ptr::NonNull};

/// A validation parent owned by the test thread. Keep it live until the child detaches.
pub struct Window {
    parent: Retained<NSView>,
    window: Retained<NSWindow>,
}

impl Window {
    /// Open a native parent of the expected size on the GUI thread.
    ///
    /// # Errors
    /// Returns an error for empty bounds or a failed window server request.
    pub fn new(width: u16, height: u16) -> Result<Self> {
        ensure!(width > 0 && height > 0, "empty test window");
        let main = MainThreadMarker::new().context("AppKit main thread")?;
        let app = NSApplication::sharedApplication(main);
        if !app.isRunning() {
            app.finishLaunching();
        }
        // SAFETY: Initialize the window on the main thread and keep ownership through close.
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(main),
                NSRect::new(
                    NSPoint::ZERO,
                    NSSize::new(f64::from(width), f64::from(height)),
                ),
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                false,
            );
            window.setReleasedWhenClosed(false);
            window
        };
        window.center();
        window.orderFrontRegardless();
        let parent = window.contentView().context("no content view")?;
        Ok(Self { parent, window })
    }

    /// Parent handle type passed to VST3.
    pub const PLATFORM: vst3::Steinberg::FIDString = vst3::Steinberg::kPlatformTypeNSView;

    /// Borrow the parent handle for CLAP attachment.
    pub fn clap(&self) -> clack_extensions::gui::Window<'static, '_> {
        // SAFETY: The NSView remains owned by this host for the borrowed lifetime.
        unsafe { clack_extensions::gui::Window::from_cocoa_nsview(self.ptr()) }
    }

    /// Check that a visible editor fills the parent.
    ///
    /// # Errors
    /// Fails on missing, invisible or incorrectly sized content.
    pub fn verify_child(&self) -> Result<()> {
        self.verify(&self.parent)
    }

    /// Return the native handle while this parent is alive.
    pub fn ptr(&self) -> *mut c_void {
        NonNull::from(&*self.parent).cast().as_ptr()
    }

    /// Content view for hosts that embed a separate AU container.
    pub fn parent(&self) -> &NSView {
        &self.parent
    }

    /// Set the size of the content view in points.
    pub fn resize(&self, w: f64, h: f64) {
        self.window.setContentSize(NSSize::new(w, h));
    }

    /// Check a specific view, including an AU-provided container.
    ///
    /// # Errors
    /// Fails if a child or backing layer is missing, hidden or incorrectly sized.
    pub fn verify(&self, view: &NSView) -> Result<()> {
        self.window.displayIfNeeded();
        run_loop();
        let children = view.subviews();
        ensure!(children.len() == 1, "expected one rendering surface");
        let child = children.firstObject().context("missing GPUI surface")?;
        ensure!(
            !child.isHidden() && child.window().is_some(),
            "editor hidden or detached"
        );
        ensure!(
            child.frame() == view.bounds(),
            "child {:?} does not fill parent {:?}",
            child.frame(),
            view.bounds()
        );
        let layer = child.layer().context("missing Metal layer")?;
        ensure!(
            CALayer::frame(&layer) == child.bounds(),
            "incorrect layer bounds"
        );
        Ok(())
    }

    /// Wait for the plug-in to release the window.
    ///
    /// # Errors
    /// Fails on an orphaned child or a failed server query.
    pub fn detached(&self) -> Result<()> {
        run_loop();
        ensure!(self.parent.subviews().is_empty(), "orphaned editor");
        Ok(())
    }
}

fn run_loop() {
    NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.12));
}

impl Drop for Window {
    fn drop(&mut self) {
        self.window.close();
    }
}

/// Audio Unit argument for a Cocoa view factory compiled against Apple's
/// desktop AUCocoaUIBase headers. For a Rust factory declared with objc2's
/// opaque AudioUnit type, pass the original handle instead.
#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct CocoaUnit(pub objc2_audio_toolbox::AudioUnit);

// SAFETY: The SDK declares ComponentInstanceRecord * for this argument.
// Its record contains one long[1]. objc2 uses the opaque spelling of the
// same pointer and this transparent wrapper never accesses the pointee.
unsafe impl objc2::encode::Encode for CocoaUnit {
    const ENCODING: objc2::encode::Encoding =
        objc2::encode::Encoding::Pointer(&objc2::encode::Encoding::Struct(
            "ComponentInstanceRecord",
            &[<[std::ffi::c_long; 1]>::ENCODING],
        ));
}

#[cfg(test)]
mod tests {
    use super::CocoaUnit;
    use objc2::encode::Encode;

    #[test]
    fn cocoa_factory_uses_desktop_component_record_encoding() {
        assert_eq!(
            CocoaUnit::ENCODING.to_string(),
            "^{ComponentInstanceRecord=[1q]}"
        );
        assert_eq!(
            size_of::<CocoaUnit>(),
            size_of::<objc2_audio_toolbox::AudioUnit>()
        );
    }
}
