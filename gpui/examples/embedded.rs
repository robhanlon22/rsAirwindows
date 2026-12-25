//! Smoke test for a real embedded Render entity on the AppKit main thread.
#[cfg(not(target_os = "macos"))]
fn main() {
    println!("This test requires AppKit.");
}

#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    use airwindows_gpui::Editor;
    use anyhow::{Context as _, ensure};
    use baseview::{WindowSettings, dpi::NativeSize};
    use gpui::{
        Context, InteractiveElement, IntoElement, MouseButton, Render, Styled, Window, div,
    };
    use objc2::{MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::{
        NSApplication, NSBackingStoreType, NSEvent, NSEventModifierFlags, NSEventType, NSWindow,
        NSWindowStyleMask,
    };
    use objc2_foundation::{NSDate, NSPoint, NSRect, NSRunLoop, NSSize};
    use raw_window_handle::{AppKitWindowHandle, WindowHandle};
    use std::{
        ptr::NonNull,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering::Relaxed},
        },
        time::Duration,
    };

    #[derive(Default)]
    struct State {
        ticks: AtomicUsize,
        clicks: AtomicUsize,
        width: AtomicUsize,
        closed: AtomicUsize,
    }
    struct Probe(Arc<State>);

    impl Drop for Probe {
        fn drop(&mut self) {
            self.0.closed.fetch_add(1, Relaxed);
        }
    }
    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let state = Arc::clone(&self.0);
            div().size_full().bg(gpui::rgb(0x101418)).on_mouse_down(
                MouseButton::Left,
                cx.listener(move |_, event: &gpui::MouseDownEvent, _, _| {
                    state.clicks.store(event.click_count, Relaxed);
                }),
            )
        }
    }

    let marker = MainThreadMarker::new().context("AppKit main thread")?;
    let app = NSApplication::sharedApplication(marker);
    app.finishLaunching();
    let rect = NSRect::new(NSPoint::ZERO, NSSize::new(640., 360.));
    // SAFETY: Main thread. The retained window outlives both test editors.
    let window = unsafe {
        let window = NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(marker),
            rect,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        );
        window.setReleasedWhenClosed(false);
        window
    };
    let parent = window.contentView().context("no parent")?;
    let raw = AppKitWindowHandle::new(NonNull::from(&*parent).cast());
    // SAFETY: The host view is retained for the duration of the test.
    let handle = unsafe { WindowHandle::borrow_raw(raw.into()) };
    let pump =
        || NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.12));
    window.orderBack(None);
    for width in [320, 480] {
        let state = Arc::new(State::default());
        let build = Arc::clone(&state);
        let size = Arc::clone(&state);
        let editor = Editor::attach(
            handle,
            WindowSettings::new()
                .with_size(NativeSize::new(640, 360))
                .with_min_size(NativeSize::new(160, 90))
                .with_max_size(NativeSize::new(960, 540)),
            Duration::from_millis(20),
            move |_| Probe(build),
            |v, _| {
                v.0.ticks.fetch_add(1, Relaxed);
            },
            move |s| size.width.store(s.width as usize, Relaxed),
        )?;
        let child = parent.subviews().firstObject().context("no child")?;
        ensure!(child.isHidden() && editor.show());
        pump();
        ensure!(!child.isHidden() && state.ticks.load(Relaxed) > 0);
        ensure!(editor.resize(NativeSize::new(width, 180)));
        window.setContentSize(NSSize::new(f64::from(width), 180.));
        pump();
        ensure!(state.width.load(Relaxed) == width as usize);
        ensure!(child.frame() == parent.bounds());
        ensure!(child.layer().context("no layer")?.frame() == child.bounds());
        for count in 1..=2 {
            for kind in [
                NSEventType::MouseMoved,
                NSEventType::LeftMouseDown,
                NSEventType::LeftMouseUp,
            ] {
                let event=NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                    kind,NSPoint::new(52.,96.),NSEventModifierFlags::empty(),0.,window.windowNumber(),None,0,1,0.
                ).context("no mouse event")?;
                match kind {
                    NSEventType::MouseMoved => child.mouseMoved(&event),
                    NSEventType::LeftMouseDown => child.mouseDown(&event),
                    _ => child.mouseUp(&event),
                }
            }
            ensure!(
                state.clicks.load(Relaxed) == count,
                "input did not reach the view"
            );
        }
        ensure!(editor.hide() && child.isHidden());
        let before = state.ticks.load(Relaxed);
        pump();
        ensure!(before == state.ticks.load(Relaxed));
        ensure!(editor.show());
        pump();
        ensure!(before < state.ticks.load(Relaxed));
        drop(child);
        drop(editor);
        pump();
        ensure!(parent.subviews().is_empty());
        ensure!(
            state.closed.load(Relaxed) == 1,
            "GPUI entity retained after closing"
        );
    }
    window.close();
    println!("Embedded GPUI passed resize, input, visibility, teardown and reopen.");
    Ok(())
}
