//! Baseview owns the child and forwards input. GPUI owns the surface, glyph
//! atlas and draw list. The DAW keeps control of the main run loop.
use crate::baseview::{
    Event, EventStatus, HandlerError, MouseEvent, TimerHandle, WindowHandler, WindowSettings,
    WindowSize, dpi::NativeSize,
};
use crate::gpui::PlatformWindow;
use crate::{canvas::Type, desk::Desk};
use airwindows_gpui::{Editor, Surface};
use airwindows_panel::{Edit, Notify, Panel, Size, View};
use raw_window_handle::WindowHandle;
use std::{cell::RefCell, io, time::Duration};

struct Contents {
    desk: Desk,
    fonts: Type,
    scale: f32,
}

impl Contents {
    fn resize(&mut self, window: WindowSize) {
        let native = window.to_native_size::<u32>();
        let size = Size {
            width: native.width,
            height: native.height,
        };
        // A host can briefly collapse a view to zero during attachment.
        if !(64..=16_384).contains(&size.width) || !(64..=16_384).contains(&size.height) {
            self.scale = 0.;
            self.desk.cancel();
            return;
        }
        self.scale = window.physical.width as f32 / size.width as f32;
        self.desk.resize(size);
    }

    fn paint(&mut self, surface: &Surface) {
        if self.scale <= 0. {
            return;
        }
        let scene = self.desk.scene(
            self.scale,
            surface.sprite_atlas().as_ref(),
            &mut self.fonts,
            surface.appearance(),
        );
        surface.draw(&scene);
    }
}

struct Handler {
    contents: RefCell<Contents>,
    notify: Notify,
    surface: Surface,
}

impl Handler {
    fn new(surface: Surface, panel: Panel, notify: Notify) -> io::Result<Self> {
        let mut contents = Contents {
            desk: Desk::new(panel),
            fonts: Type::new().ok_or_else(|| io::Error::other("No system font"))?,
            scale: 1.,
        };
        contents.resize(surface.size());
        Ok(Self {
            contents: RefCell::new(contents),
            notify,
            surface,
        })
    }

    fn send(&self, edits: Vec<Edit>) {
        for edit in edits {
            (self.notify)(edit);
        }
    }
}

impl Drop for Handler {
    fn drop(&mut self) {
        let surface = self.contents.get_mut();
        surface.desk.cancel();

        let edits = surface.desk.edits();
        self.send(edits);
    }
}

impl WindowHandler for Handler {
    fn draw(&self) -> Result<(), HandlerError> {
        if let Ok(mut surface) = self.contents.try_borrow_mut() {
            surface.paint(&self.surface);
        }
        Ok(())
    }

    fn resized(&self, new_size: WindowSize) -> Result<(), HandlerError> {
        if let Ok(mut surface) = self.contents.try_borrow_mut() {
            surface.resize(new_size);
            let edits = surface.desk.edits();
            drop(surface);
            self.send(edits);
        }
        self.surface.context().request_redraw();
        Ok(())
    }

    fn on_event(&self, event: Event) -> EventStatus {
        let Ok(mut surface) = self.contents.try_borrow_mut() else {
            return EventStatus::Ignored;
        };
        let scale = surface.scale;
        if scale <= 0. {
            return EventStatus::Ignored;
        }
        let old = (surface.desk.active(), surface.desk.hover);
        let handled = surface.desk.event(&event, scale);
        let edits = surface.desk.edits();
        let changed = !edits.is_empty()
            || old != (surface.desk.active(), surface.desk.hover)
            || !matches!(event, Event::Mouse(MouseEvent::CursorMoved { .. }))
            || surface
                .desk
                .active()
                .is_some_and(|i| surface.desk.layout.controls[i].id == crate::layout::DISPLAY);
        drop(surface);
        self.send(edits);
        if !handled {
            return EventStatus::Ignored;
        }
        if matches!(event, Event::Mouse(MouseEvent::ButtonPressed { .. })) {
            let _ = self.surface.context().focus();
        }
        if changed {
            self.surface.context().request_redraw();
        }
        EventStatus::Captured
    }

    fn on_timer(&self, _: &TimerHandle) {
        (self.notify)(Edit::Poll);
        let changed = self
            .contents
            .try_borrow_mut()
            .is_ok_and(|mut s| s.desk.refresh());
        if changed {
            self.surface.context().request_redraw();
        }
    }
}

struct Child {
    window: Option<Editor>,
    #[cfg(target_os = "linux")]
    events: std::sync::mpsc::Receiver<Edit>,
    #[cfg(target_os = "linux")]
    notify: Notify,
}

impl View for Child {
    fn visible(&self, show: bool) -> bool {
        self.window
            .as_ref()
            .is_some_and(|w| if show { w.show() } else { w.hide() })
    }

    fn resize(&self, size: Size) -> bool {
        self.window
            .as_ref()
            .is_some_and(|w| w.resize(NativeSize::new(size.width, size.height)))
    }

    fn poll(&self) {
        #[cfg(target_os = "linux")]
        for edit in self.events.try_iter() {
            (self.notify)(edit);
        }
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        // Close first to flush a possible final gesture from the X11 loop.
        drop(self.window.take());
        self.poll();
    }
}

#[cfg(not(target_os = "linux"))]
fn create(
    parent: WindowHandle<'_>,
    settings: WindowSettings,
    panel: Panel,
    notify: Notify,
) -> Option<Child> {
    // The portable builder is Send, but AppKit and Win32 construct the
    // child synchronously on this thread. Move the UI-only callback into
    // the handler here. Never assert Send for a DAW interface.
    thread_local! {
        static BUILD: RefCell<Option<Notify>> = const { RefCell::new(None) };
    }
    struct Restore(Option<Notify>);
    impl Drop for Restore {
        fn drop(&mut self) {
            BUILD.set(self.0.take());
        }
    }
    let _restore = Restore(BUILD.replace(Some(notify)));
    let window = Editor::attach_scene(
        parent,
        settings,
        Duration::from_millis(30),
        move |context| {
            let notify = BUILD
                .take()
                .ok_or_else(|| io::Error::other("Wrong editor thread"))?;
            Ok(Handler::new(context, panel, notify)?)
        },
    )
    .inspect_err(|error| {
        use io::Write;
        let _ = writeln!(
            io::stderr(),
            "rsAirwindows editor could not open ({error:#})"
        );
    })
    .ok()?;
    Some(Child {
        window: Some(window),
    })
}

#[cfg(target_os = "linux")]
fn create(
    parent: WindowHandle<'_>,
    settings: WindowSettings,
    panel: Panel,
    notify: Notify,
) -> Option<Child> {
    // X11 has a dedicated event thread. Native adapters drain only on
    // their registered main-thread timer. Audio never touches this queue.
    let (sender, events) = std::sync::mpsc::channel();
    let window = Editor::attach_scene(
        parent,
        settings,
        Duration::from_millis(30),
        move |context| {
            let notify = std::rc::Rc::new(move |edit| {
                let _ = sender.send(edit);
            });
            Ok(Handler::new(context, panel, notify)?)
        },
    )
    .ok()?;
    Some(Child {
        window: Some(window),
        events,
        notify,
    })
}

pub(crate) fn open(
    parent: WindowHandle<'_>,
    size: Size,
    panel: Panel,
    notify: Notify,
) -> Option<Box<dyn View>> {
    let settings = WindowSettings::new()
        .with_title(panel.desc.plugin_name())
        .with_size(NativeSize::new(size.width, size.height));
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        create(parent, settings, panel, notify)
    }))
    .ok()
    .flatten()
    .map(|v| Box::new(v) as Box<dyn View>)
}
