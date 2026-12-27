//! GPUI's embedded application entry point on the host's event loop.
//! Adapted from the rsMeter editor (MIT, see ../LICENSE).
use super::{
    Surface,
    platform::{Host, Tasks},
};
use anyhow::{Result, anyhow};
use baseview::{
    Event, EventStatus, HandlerError, MouseButton, MouseEvent, TimerHandle, WindowEvent,
    WindowHandler, WindowSize, dpi::NativeSize,
};
use futures::FutureExt;
use gpui::{
    AppContext, Application, ApplicationHandle, Context, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, PlatformWindow, Point, Render,
    WindowBounds, WindowHandle, WindowOptions, point, px,
};
use keyboard_types::{Key, KeyState, KeyboardEvent, NamedKey};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

pub(super) struct View<V: Render> {
    app: ApplicationHandle,
    handle: WindowHandle<V>,
    surface: Surface,
    tasks: Tasks,
    tick: fn(&mut V, &mut Context<'_, V>),
    resized: Box<dyn Fn(NativeSize<u32>)>,
    last_click: Cell<Option<(Instant, Point<Pixels>)>>,
    down: Cell<usize>,
}

impl<V: Render> View<V> {
    pub(super) fn new(
        surface: Surface,
        build: impl FnOnce(&mut Context<'_, V>) -> V + 'static,
        tick: fn(&mut V, &mut Context<'_, V>),
        resized: Box<dyn Fn(NativeSize<u32>)>,
    ) -> Result<Self> {
        let (host, tasks) = Host::new(surface.clone());
        // This is GPUI's external-event-loop entry point. It does not call
        // NSApplication.run or open a second top-level window.
        let app = Application::with_platform(Rc::new(host)).run_embedded(|_| {});
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(surface.bounds())),
            titlebar: None,
            focus: false,
            ..Default::default()
        };

        let opening = app.update(|cx| {
            cx.open_window(options, move |window, cx| {
                cx.new(|cx| {
                    // Redraw even a static or held view after a theme change.
                    cx.observe_window_appearance(window, |_, _, cx| cx.notify())
                        .detach();
                    build(cx)
                })
            })
        });
        tasks.run();
        let handle = opening
            .now_or_never()
            .ok_or_else(|| anyhow!("GPUI window creation was deferred"))??;

        Ok(Self {
            app,
            handle,
            surface,
            tasks,
            tick,
            resized,
            last_click: Cell::default(),
            down: Cell::default(),
        })
    }

    fn click_count(&self, position: Point<Pixels>) -> usize {
        let now = Instant::now();
        if let Some((last, p)) = self.last_click.take()
            && now.duration_since(last) < Duration::from_millis(450)
            && (p.x - position.x).abs() < px(5.)
            && (p.y - position.y).abs() < px(5.)
        {
            2
        } else {
            self.last_click.set(Some((now, position)));
            1
        }
    }

    fn blur(&self) {
        let _ = self
            .app
            .update(|cx| self.handle.update(cx, |_, window, cx| window.blur(cx)));
    }

    // Reserve only button navigation and activation when the host forwards
    // keys. Do not steal space from the DAW if no button has focus.
    fn key(&self, event: &KeyboardEvent) -> EventStatus {
        let modifiers = event.modifiers;
        if modifiers.ctrl() || modifiers.alt() || modifiers.meta() || event.is_composing {
            return EventStatus::Ignored;
        }
        let key = match &event.key {
            Key::Named(NamedKey::Tab) => "tab",
            Key::Named(NamedKey::Enter) if !modifiers.shift() => "enter",
            Key::Character(ch) if ch == " " && !modifiers.shift() => "space",
            Key::Named(NamedKey::Escape) if event.state == KeyState::Down => "escape",
            _ => return EventStatus::Ignored,
        };
        let focused = || {
            self.app
                .update(|cx| {
                    self.handle
                        .update(cx, |_, window, cx| window.focused(cx).is_some())
                })
                .unwrap_or(false)
        };
        if key != "tab" && !focused() {
            return EventStatus::Ignored;
        }
        if key == "escape" {
            self.blur();
            return EventStatus::Captured;
        }
        let keystroke = gpui::Keystroke {
            key: key.into(),
            modifiers: gpui::Modifiers {
                shift: modifiers.shift(),
                ..Default::default()
            },
            ..Default::default()
        };
        if event.state == KeyState::Down {
            self.surface
                .send_input(PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke,
                    is_held: event.repeat,
                    prefer_character_input: false,
                }));
            if key == "tab" {
                let _ = self.app.update(|cx| {
                    self.handle.update(cx, |_, window, cx| {
                        if modifiers.shift() {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                    })
                });
            }
        } else {
            self.surface
                .send_input(PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }));
        }
        if key == "tab" && !focused() {
            EventStatus::Ignored
        } else {
            EventStatus::Captured
        }
    }
}

impl<V: Render> WindowHandler for View<V> {
    fn draw(&self) -> Result<(), HandlerError> {
        self.surface.frame();
        Ok(())
    }

    fn resized(&self, dimensions: WindowSize) -> Result<(), HandlerError> {
        (self.resized)(dimensions.into());
        Ok(())
    }

    fn on_timer(&self, _: &TimerHandle) {
        self.tasks.run();
        let _ = self
            .app
            .update(|cx| self.handle.update(cx, |view, _, cx| (self.tick)(view, cx)));
    }

    fn on_event(&self, event: Event) -> EventStatus {
        let mouse = match event {
            Event::Mouse(mouse) => mouse,
            Event::Keyboard(event) => return self.key(&event),
            Event::Window(WindowEvent::Unfocused | WindowEvent::WillClose) => {
                self.blur();
                self.down.set(0);
                return EventStatus::Ignored;
            }
            _ => return EventStatus::Ignored,
        };
        let position = self.surface.mouse_position();
        let button = gpui::MouseButton::Left;

        let modifiers = match mouse {
            MouseEvent::CursorMoved { modifiers, .. }
            | MouseEvent::ButtonPressed { modifiers, .. }
            | MouseEvent::ButtonReleased { modifiers, .. }
            | MouseEvent::WheelScrolled { modifiers, .. } => gpui::Modifiers {
                control: modifiers.ctrl(),
                shift: modifiers.shift(),
                alt: modifiers.alt(),
                platform: modifiers.meta(),
                function: modifiers.contains(keyboard_types::Modifiers::FN),
            },
            _ => gpui::Modifiers::default(),
        };
        let input = match mouse {
            MouseEvent::CursorMoved { position, .. } => {
                let scale = self.surface.scale_factor();
                PlatformInput::MouseMove(MouseMoveEvent {
                    modifiers,
                    position: point(px(position.x as f32 / scale), px(position.y as f32 / scale)),
                    pressed_button: (self.down.get() > 0).then_some(button),
                })
            }
            MouseEvent::ButtonPressed {
                button: MouseButton::Left,
                ..
            } => {
                let _ = self.surface.context().focus();
                let click_count = self.click_count(position);
                self.down.set(click_count);
                PlatformInput::MouseDown(MouseDownEvent {
                    position,
                    button,
                    modifiers,
                    click_count,
                    ..Default::default()
                })
            }
            MouseEvent::ButtonReleased {
                button: MouseButton::Left,
                ..
            } => {
                let click_count = self.down.replace(0);
                PlatformInput::MouseUp(MouseUpEvent {
                    position,
                    button,
                    modifiers,
                    click_count,
                })
            }
            MouseEvent::WheelScrolled { delta, .. } => {
                let delta = match delta {
                    baseview::ScrollDelta::Lines { x, y } => gpui::ScrollDelta::Lines(point(x, y)),
                    baseview::ScrollDelta::Pixels { x, y } => {
                        let scale = self.surface.scale_factor();
                        gpui::ScrollDelta::Pixels(point(px(x / scale), px(y / scale)))
                    }
                };
                PlatformInput::Scroll(gpui::ScrollEvent {
                    position,
                    delta,
                    modifiers,
                    ..Default::default()
                })
            }
            MouseEvent::CursorLeft => PlatformInput::MouseExited(MouseExitEvent {
                position,
                ..Default::default()
            }),
            _ => return EventStatus::Ignored,
        };
        self.surface.send_input(input);
        EventStatus::Captured
    }
}
