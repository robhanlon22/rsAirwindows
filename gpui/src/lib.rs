//! Embed a GPUI view or scene in a DAW window without taking over the process.
//!
//! Use [Editor::attach] for a [gpui::Render] view, or [Editor::attach_scene]
//! for a direct [gpui::Scene] renderer. The host owns the parent and event loop.
//! Create and drop the editor on the host UI thread before releasing the parent.
//! On X11, the child has its own event thread. Send observations to that thread
//! and route host-only work back to the host, never through the audio callback.
//!
//! A view gets one opaque window, mouse input, keyboard navigation for buttons
//! and a configurable refresh timer. Choose a [Palette] for the window's current
//! appearance at render time.
//! Menus, application shutdown, credentials, file dialogs and clipboard access
//! stay with the host. Views must not start long-running or detached workers.

mod appearance;
mod embedded;
mod palette;
mod platform;
mod surface;

pub use baseview;
pub use gpui;
pub use palette::Palette;
pub use raw_window_handle;
pub use surface::Surface;

use anyhow::{Result, anyhow, ensure};
use baseview::{
    Event, EventStatus, HandlerError, TimerHandle, Window, WindowHandler, WindowSettings,
    WindowSize, dpi::NativeSize,
};
use gpui::{Context, PlatformTextSystem, Render};
use raw_window_handle::WindowHandle;
use std::{
    cell::Cell,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Duration,
};

/// The system font backend used by the embedded GPUI application.
pub fn text_system() -> Arc<dyn PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    {
        Arc::new(gpui_platform_apple::AppleTextSystem::new())
    }
    #[cfg(target_os = "windows")]
    {
        Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("Segoe UI"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("DejaVu Sans"))
    }
}

/// A native child. Dropping it closes the editor and stops its timer.
pub struct Editor {
    window: Window,
    visible: Arc<AtomicBool>,
}

impl std::fmt::Debug for Editor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Editor")
            .field("size", &self.window.size())
            .field("visible", &self.visible.load(Relaxed))
            .finish_non_exhaustive()
    }
}

impl Editor {
    /// Attach a hidden GPUI view. Supply the initial size and optional constraints
    /// through the window settings. The view can call `cx.notify()` from `tick`
    /// when its state changes. The size callback receives accepted dimensions
    /// in points on AppKit and physical pixels on Windows and X11.
    ///
    /// # Errors
    /// Returns an error if the child, renderer, GPUI window or timer cannot start.
    pub fn attach<V: Render>(
        parent: WindowHandle<'_>,
        settings: WindowSettings,
        interval: Duration,
        build: impl FnOnce(&mut Context<'_, V>) -> V + Send + 'static,
        tick: fn(&mut V, &mut Context<'_, V>),
        resized: impl Fn(NativeSize<u32>) + Send + 'static,
    ) -> Result<Self> {
        Self::attach_scene(parent, settings, interval, move |surface| {
            embedded::View::new(surface, build, tick, Box::new(resized))
        })
    }

    /// Attach a hidden scene renderer with raw Baseview events. The bridge
    /// resizes the surface before the handler's resize callback. Draw via
    /// [gpui::PlatformWindow::draw] and the atlas on the supplied [Surface].
    ///
    /// # Errors
    /// Returns an error if child creation, GPU setup, the timer or `build` fails.
    pub fn attach_scene<H: WindowHandler>(
        parent: WindowHandle<'_>,
        settings: WindowSettings,
        interval: Duration,
        build: impl FnOnce(Surface) -> Result<H> + Send + 'static,
    ) -> Result<Self> {
        #[cfg(target_os = "macos")]
        ensure!(
            objc2::MainThreadMarker::new().is_some(),
            "expected the AppKit main thread"
        );
        ensure!(!interval.is_zero(), "expected a positive refresh interval");
        let visible = Arc::new(AtomicBool::new(false));
        let requested = Arc::clone(&visible);
        let window = Window::create(settings.with_parent(&parent), move |ctx| {
            let create = || -> Result<_> {
                let timer = ctx.create_timer(interval).map_err(|e| anyhow!("{e}"))?;
                let surface = Surface::new(ctx)?;
                let inner = build(surface.clone())?;
                Ok(Driver {
                    inner,
                    surface,
                    _timer: timer,
                    requested,
                    shown: Cell::new(false),
                })
            };
            create().map_err(|e| HandlerError::from_boxed(e.into_boxed_dyn_error()))
        })
        .map_err(|e| anyhow!("{e}"))?;
        Ok(Self { window, visible })
    }

    /// Show a newly attached or previously hidden child.
    pub fn show(&self) -> bool {
        self.visible.store(true, Relaxed);
        self.window.show().is_ok() && self.window.request_poll().is_ok()
    }

    /// Hide the child, preserving its contents and suspending its refresh timer.
    pub fn hide(&self) -> bool {
        self.visible.store(false, Relaxed);
        self.window.hide().is_ok() && self.window.request_poll().is_ok()
    }

    /// Request a size in the host's native units.
    pub fn resize(&self, size: NativeSize<u32>) -> bool {
        size.width > 0 && size.height > 0 && self.window.resize(size).is_ok()
    }
}

struct Driver<H> {
    inner: H,
    surface: Surface,
    // Baseview 0.4.2's X11 callback holds a Weak reference. Retain the
    // handle for as long as this child needs ticks on every platform.
    _timer: TimerHandle,
    requested: Arc<AtomicBool>,
    shown: Cell<bool>,
}

impl<H: WindowHandler> WindowHandler for Driver<H> {
    fn poll(&self) {
        let visible = self.requested.load(Relaxed);
        if self.shown.replace(visible) != visible {
            #[cfg(target_os = "macos")]
            self.surface.show_child(visible);
            if visible {
                self.surface.refresh_appearance(true);
                self.surface.context().request_redraw();
            }
        }
        if visible {
            self.inner.poll();
        }
    }

    fn draw(&self) -> Result<(), HandlerError> {
        if self.requested.load(Relaxed) {
            self.inner.draw()?;
        }
        Ok(())
    }

    fn resized(&self, size: WindowSize) -> Result<(), HandlerError> {
        self.surface.resized(size);
        self.inner.resized(size)
    }

    fn on_timer(&self, timer: &TimerHandle) {
        if self.requested.load(Relaxed) {
            self.surface.refresh_appearance(false);
            #[cfg(not(target_os = "macos"))]
            self.surface.retry();
            self.inner.on_timer(timer);
        }
    }

    fn on_event(&self, event: Event) -> EventStatus {
        self.inner.on_event(event)
    }
}
