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
        Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
        StatefulInteractiveElement, Styled, Window, WindowAppearance, div,
    };
    use objc2::{MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::{
        NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
        NSApplication, NSBackingStoreType, NSEvent, NSEventModifierFlags, NSEventType, NSWindow,
        NSWindowStyleMask,
    };
    use objc2_foundation::{NSDate, NSPoint, NSRect, NSRunLoop, NSSize, NSString};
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
        appearance: AtomicUsize,
        clicks: AtomicUsize,
        activated: AtomicUsize,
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
        fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let state = Arc::clone(&self.0);
            let palette = airwindows_gpui::Palette::jade(window.appearance());
            state.appearance.store(palette.surface as usize, Relaxed);
            div()
                .size_full()
                .bg(gpui::rgb(palette.surface))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |_, event: &gpui::MouseDownEvent, _, _| {
                        state.clicks.store(event.click_count, Relaxed);
                    }),
                )
                .children((1..=2).map(|n| {
                    div()
                        .id(n)
                        .tab_index(n as isize)
                        .size(gpui::px(20.))
                        .on_click(cx.listener(move |probe, _: &gpui::ClickEvent, _, _| {
                            probe.0.activated.store(n, Relaxed);
                        }))
                }))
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
    // SAFETY: AppKit exports these immutable names for the process lifetime.
    let (light, dark) = unsafe {
        (
            NSAppearance::appearanceNamed(NSAppearanceNameAqua).context("no Aqua")?,
            NSAppearance::appearanceNamed(NSAppearanceNameDarkAqua).context("no Dark Aqua")?,
        )
    };
    let raw = AppKitWindowHandle::new(NonNull::from(&*parent).cast());
    // SAFETY: The host view is retained for the duration of the test.
    let handle = unsafe { WindowHandle::borrow_raw(raw.into()) };
    let pump =
        || NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.12));
    window.orderBack(None);
    for width in [320, 480] {
        parent.setAppearance(Some(&light));
        let state = Arc::new(State::default());
        let painted = |mode| {
            state.appearance.load(Relaxed) == airwindows_gpui::Palette::jade(mode).surface as usize
        };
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
        ensure!(painted(WindowAppearance::Light), "failed to inherit Aqua");
        parent.setAppearance(Some(&dark));
        for _ in 0..8 {
            pump();
            if painted(WindowAppearance::Dark) {
                break;
            }
        }
        ensure!(
            painted(WindowAppearance::Dark),
            "static view did not redraw in Dark Aqua"
        );
        ensure!(editor.resize(NativeSize::new(width, 180)));
        window.setContentSize(NSSize::new(f64::from(width), 180.));
        pump();
        ensure!(state.width.load(Relaxed) == width as usize);
        ensure!(child.frame() == parent.bounds());
        ensure!(child.layer().context("no layer")?.frame() == child.bounds());
        let key = |code, text: &str, shift: bool| -> anyhow::Result<()> {
            let text = NSString::from_str(text);
            let flags = if shift {
                NSEventModifierFlags::Shift
            } else {
                NSEventModifierFlags::empty()
            };
            for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
                let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                    kind, NSPoint::ZERO, flags, 0., window.windowNumber(), None,
                    &text, &text, false, code,
                ).context("no key event")?;
                if kind == NSEventType::KeyDown {
                    child.keyDown(&event);
                } else {
                    child.keyUp(&event);
                }
            }
            pump();
            Ok(())
        };
        key(48, "\t", false)?;
        key(36, "\r", false)?;
        ensure!(state.activated.load(Relaxed) == 1, "Tab and Return");
        key(48, "\t", false)?;
        key(49, " ", false)?;
        ensure!(state.activated.load(Relaxed) == 2, "next button and Space");
        key(48, "\t", true)?;
        key(36, "\r", false)?;
        ensure!(state.activated.load(Relaxed) == 1, "Shift-Tab and Return");
        key(53, "\u{1b}", false)?;
        key(49, " ", false)?;
        ensure!(state.activated.load(Relaxed) == 1, "Escape releases focus");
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
        parent.setAppearance(Some(&light));
        let before = state.ticks.load(Relaxed);
        pump();
        ensure!(before == state.ticks.load(Relaxed));
        ensure!(editor.show());
        pump();
        ensure!(before < state.ticks.load(Relaxed));
        ensure!(
            painted(WindowAppearance::Light),
            "show did not refresh Aqua"
        );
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
    println!("Embedded GPUI passed appearance, resize, input, visibility, teardown and reopen.");
    Ok(())
}
