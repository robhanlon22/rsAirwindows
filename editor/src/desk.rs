use crate::baseview::{Event, MouseButton, MouseEvent, ScrollDelta, WindowEvent};
use crate::{
    layout::{Control, DISPLAY, Layout},
    meter::Meter,
};
use airwindows_panel::{Edit, Panel};
use keyboard_types::{Key, KeyState, KeyboardEvent, NamedKey};
use std::time::{Duration, Instant};

struct Drag {
    index: usize,
    raw: f32,
    sent: bool,
    relative: bool,
}

pub(crate) struct Desk {
    pub(crate) panel: Panel,
    pub(crate) layout: Layout,
    pub(crate) meter: Meter,
    pub(crate) lights: [f32; 4],
    pub(crate) focus: Option<usize>,
    pub(crate) hover: Option<usize>,
    pub(crate) typing: Option<String>,
    pub(crate) invalid: bool,
    pub(crate) blend: f32,
    values: Vec<f32>,
    drag: Option<Drag>,
    cursor: [f32; 2],
    click: Option<(Instant, [f32; 2])>,
    edits: Vec<Edit>,
}

impl Desk {
    pub(crate) fn new(panel: Panel) -> Self {
        let layout = Layout::new(panel.desc);
        let meter = Meter::new(panel.desc.name, layout.meter);
        let values = (0..panel.desc.params.len()).map(&panel.value).collect();
        Self {
            panel,
            layout,
            meter,
            values,
            blend: 0.25,
            lights: [0.; 4],
            focus: None,
            hover: None,
            cursor: [-1.; 2],
            click: None,
            drag: None,
            typing: None,
            invalid: false,
            edits: Vec::new(),
        }
    }

    pub(crate) fn refresh(&mut self) -> bool {
        let mut dirty = false;
        let held = self.drag.as_ref().map(|d| self.layout.controls[d.index].id);
        for (i, value) in self.values.iter_mut().enumerate() {
            let latest = (self.panel.value)(i);
            if Some(i) != held && latest != *value {
                *value = latest;
                dirty = true;
            }
        }
        self.panel.reader.drain(|reading| {
            self.lights = reading.lights;
            if matches!(
                self.panel.desc.name,
                "ConsoleHChannel" | "ConsoleHPre" | "ConsoleX2Channel" | "ConsoleX2Pre"
            ) {
                self.lights[1] = 1. - self.lights[1];
            }
            self.meter.push(reading);
            dirty = true;
        });
        dirty
    }

    pub(crate) fn active(&self) -> Option<usize> {
        self.drag
            .as_ref()
            .map(|d| d.index)
            .or_else(|| self.typing.as_ref().and(self.focus))
            .or(self.hover)
            .or(self.focus)
    }

    pub(crate) fn value(&self, id: usize) -> f32 {
        if id == DISPLAY {
            self.blend
        } else {
            self.values[id]
        }
    }

    fn default(&self, id: usize) -> f32 {
        if id == DISPLAY {
            0.25
        } else {
            self.panel.desc.params[id].default
        }
    }

    fn set(&mut self, id: usize, value: f32, gesture: bool) {
        if !value.is_finite() {
            return;
        }
        let value = value.clamp(0., 1.);
        if id == DISPLAY {
            self.blend = value;
            return;
        }
        let desc = self.panel.desc;
        let value = desc
            .menu_index(id, f64::from(value))
            .and_then(|step| desc.menu_value(id, step))
            .map_or(value, |v| v as f32);
        if self.values[id] == value {
            return;
        }
        self.values[id] = value;
        if gesture || self.drag.as_ref().is_some_and(|drag| !drag.sent) {
            self.edits.push(Edit::Begin(id));
        }
        self.edits.push(Edit::Set(id, value));
        if gesture {
            self.edits.push(Edit::End(id));
        } else if let Some(drag) = &mut self.drag {
            drag.sent = true;
        }
    }

    fn step(&mut self, index: usize, by: f32, fine: bool) {
        let id = self.layout.controls[index].id;
        let value = self.value(id);
        let desc = self.panel.desc;
        let next = if id != DISPLAY
            && let Some(old) = desc.menu_index(id, f64::from(value))
        {
            let step = old
                .saturating_add_signed(by.signum() as isize)
                .min(desc.menu_steps(id));
            desc.menu_value(id, step).map_or(value, |x| x as f32)
        } else {
            value + by * if fine { 0.001 } else { 0.01 }
        };
        self.set(id, next, true);
    }

    fn end(&mut self) {
        if let Some(drag) = self.drag.take()
            && drag.sent
        {
            self.edits
                .push(Edit::End(self.layout.controls[drag.index].id));
        }
    }

    // Release the mutable borrow of the desk before calling out to a DAW.
    // Some hosts synchronously call back into the window during an edit.
    pub(crate) fn edits(&mut self) -> Vec<Edit> {
        std::mem::take(&mut self.edits)
    }

    pub(crate) fn cancel(&mut self) {
        self.end();
        self.focus = None;
        self.typing = None;
        self.invalid = false;
        self.click = None;
    }

    fn begin(&mut self, reset: bool, fine: bool) {
        self.end();
        self.typing = None;
        self.invalid = false;
        let now = Instant::now();
        let twice = self.click.take().is_some_and(|(time, [x, y])| {
            now.duration_since(time) < Duration::from_millis(400)
                && (x - self.cursor[0]).hypot(y - self.cursor[1]) < 5.
        });
        if !twice {
            self.click = Some((now, self.cursor));
        }
        self.focus = self.hover;
        let Some(index) = self.hover else {
            if twice && self.layout.meter.contains(self.cursor) {
                self.meter = Meter::new(self.panel.desc.name, self.layout.meter);
                self.lights = [0.; 4];
            }
            return;
        };
        let ctrl = self.layout.controls[index];
        if reset || twice {
            self.set(ctrl.id, self.default(ctrl.id), true);
            return;
        }
        let raw = self.value(ctrl.id);
        let relative = !ctrl.fader || fine || (self.cursor[1] - fader_y(ctrl, raw)).abs() < 10.;
        self.drag = Some(Drag {
            index,
            raw,
            relative,
            sent: false,
        });
        if !relative {
            self.move_to(self.cursor, fine);
        }
    }

    fn move_to(&mut self, point: [f32; 2], fine: bool) {
        let previous = std::mem::replace(&mut self.cursor, point);
        self.hover = self.layout.hit(point);
        let Some(drag) = &mut self.drag else { return };
        let ctrl = self.layout.controls[drag.index];
        let speed = if fine { 0.1 } else { 1. };
        let delta = previous[1] - point[1]
            + if ctrl.fader {
                0.
            } else {
                point[0] - previous[0]
            };
        let span = if ctrl.fader { fader_span(ctrl) } else { 172. };
        if fine {
            drag.relative = true;
        }
        let value = if drag.relative {
            drag.raw + delta * speed / span
        } else {
            (fader_y(ctrl, 0.) - point[1]) / span
        }
        .clamp(0., 1.);
        drag.raw = value;
        if delta.abs() > 0. {
            self.click = None;
        }
        self.set(ctrl.id, value, false);
    }

    fn key(&mut self, event: &KeyboardEvent) -> bool {
        if self.drag.is_some()
            || event.state != KeyState::Down
            || event.modifiers.ctrl()
            || event.modifiers.meta()
        {
            return false;
        }
        let shift = event.modifiers.shift();
        if event.key == Key::Named(NamedKey::Tab) {
            let count = self.layout.controls.len();
            self.focus = Some(match (self.focus, shift) {
                (Some(index), true) => (index + count - 1) % count,
                (Some(index), false) => (index + 1) % count,
                (None, true) => count - 1,
                (None, false) => 0,
            });
            self.hover = None;
            self.typing = None;
            self.invalid = false;
            return true;
        }
        let Some(index) = self.focus else {
            return false;
        };
        self.hover = None;
        let id = self.layout.controls[index].id;
        match &event.key {
            Key::Named(NamedKey::Escape) => self.cancel(),
            Key::Named(NamedKey::ArrowUp | NamedKey::ArrowRight) => self.step(index, 1., shift),
            Key::Named(NamedKey::ArrowDown | NamedKey::ArrowLeft) => self.step(index, -1., shift),
            Key::Named(NamedKey::Home) => self.set(id, self.default(id), true),
            Key::Named(NamedKey::Backspace) if self.typing.is_some() => {
                self.typing.as_mut().and_then(String::pop);
                self.invalid = false;
            }
            Key::Named(NamedKey::Enter) if id != DISPLAY => {
                if let Some(text) = &self.typing {
                    if let Some(value) = self.panel.desc.parse_display(id, text) {
                        self.set(id, value as f32, true);
                        self.typing = None;
                        self.invalid = false;
                    } else {
                        self.invalid = true;
                    }
                } else {
                    self.typing = Some(String::new());
                }
            }
            Key::Character(s)
                if id != DISPLAY && s.chars().all(|c| "0123456789.-+".contains(c)) =>
            {
                let text = self.typing.get_or_insert_default();
                text.extend(s.chars().take(12usize.saturating_sub(text.len())));
                self.invalid = false;
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn event(&mut self, event: &Event, scale: f32) -> bool {
        match event {
            Event::Mouse(MouseEvent::CursorMoved {
                position,
                modifiers,
            }) => {
                self.move_to(
                    [position.x as f32 / scale, position.y as f32 / scale],
                    modifiers.shift(),
                );
            }
            Event::Mouse(MouseEvent::ButtonPressed {
                button: MouseButton::Left,
                modifiers,
            }) => {
                self.hover = self.layout.hit(self.cursor);
                self.begin(modifiers.alt(), modifiers.shift());
            }
            Event::Mouse(MouseEvent::ButtonReleased {
                button: MouseButton::Left,
                ..
            }) => self.end(),
            Event::Mouse(MouseEvent::CursorLeft) => self.hover = None,
            Event::Mouse(MouseEvent::WheelScrolled { delta, modifiers }) if self.drag.is_none() => {
                let Some(index) = self.layout.hit(self.cursor) else {
                    return false;
                };
                let by = match delta {
                    ScrollDelta::Lines { y, .. } => *y,
                    ScrollDelta::Pixels { y, .. } => *y / 24.,
                };
                if by != 0. {
                    self.step(index, by, modifiers.shift());
                }
            }
            Event::Keyboard(key) => return self.key(key),
            Event::Window(WindowEvent::Unfocused | WindowEvent::WillClose) => self.cancel(),
            _ => return false,
        }
        true
    }
}

pub(crate) fn fader_span(control: Control) -> f32 {
    control.area.h - 82.
}
pub(crate) fn fader_y(control: Control, value: f32) -> f32 {
    control.area.y + 36. + (1. - value) * fader_span(control)
}

use crate::{Canvas, Rect};
use airwindows_panel::Size;

/// A stateful console desk for a parent-owned GPUI scene and event loop.
pub struct Console {
    desk: Desk,
    pointer: Option<[f32; 2]>,
}

impl Console {
    /// Accept the original console descriptors, rejecting unknown names and
    /// incompatible parameter counts before constructing indexed controls.
    pub fn new(panel: Panel) -> Option<Self> {
        let count = match panel.desc.name {
            "ConsoleXChannel" | "ConsoleXPre" | "ConsoleXBuss" => 37,
            "ConsoleHChannel" => 26,
            "ConsoleHPre" => 25,
            "ConsoleHBuss" => 8,
            "ConsoleX2Channel" | "ConsoleR" => 18,
            "ConsoleX2Pre" | "ConsoleRMono" => 17,
            "ConsoleX2Buss" => 11,
            "ConsoleX3" => 22,
            "ConsoleX3Mono" => 21,
            _ => return None,
        };
        if panel.desc.params.len() != count || panel.desc.params.last()?.name != "Fader" {
            return None;
        }
        Some(Self {
            desk: Desk::new(panel),
            pointer: None,
        })
    }

    /// Natural logical size including the header.
    pub fn size(&self) -> Size {
        self.desk.layout.size
    }

    fn fit(&self, area: Rect) -> Option<(Rect, f32)> {
        let size = self.size();
        let (w, h) = (size.width as f32, size.height as f32);
        let zoom = (area.w / w).min(area.h / h);
        let [x, y] = area.mid();
        if zoom <= 0. || !zoom.is_finite() || !x.is_finite() || !y.is_finite() {
            return None;
        }
        let (w, h) = (w * zoom, h * zoom);
        Some((Rect::new(x - w / 2., y - h / 2., w, h), zoom))
    }

    /// Center the complete desk in a parent logical rectangle, preserving aspect ratio.
    pub fn paint(&self, canvas: &mut Canvas<'_>, area: Rect) {
        if let Some((frame, zoom)) = self.fit(area) {
            canvas.desk(frame, zoom, |c| self.desk.paint(c));
        }
    }

    /// Route a baseview event. Scale is physical pixels per parent logical unit.
    /// Forward moves and releases outside the desk too, so drags can finish.
    /// Returns whether the desk handled the event.
    pub fn event(&mut self, event: &Event, scale: f32, area: Rect) -> bool {
        if matches!(
            event,
            Event::Window(WindowEvent::Unfocused | WindowEvent::WillClose)
        ) {
            self.cancel();
            return true;
        }
        if matches!(event, Event::Mouse(MouseEvent::CursorLeft)) {
            self.pointer = None;
            self.desk.hover = None;
            return true;
        }
        if matches!(
            event,
            Event::Mouse(MouseEvent::ButtonReleased {
                button: MouseButton::Left,
                ..
            })
        ) {
            return self.desk.drag.is_some() && self.desk.event(event, scale);
        }
        let Some((frame, zoom)) = self.fit(area) else {
            return false;
        };
        if !scale.is_finite() || scale <= 0. {
            return false;
        }
        if let Event::Mouse(mouse) = event {
            if let MouseEvent::CursorMoved { position, .. } = mouse {
                self.pointer = Some([position.x as f32, position.y as f32]);
            }
            let Some([x, y]) = self.pointer else {
                return false;
            };
            let parent = [x / scale, y / scale];
            let local = [(parent[0] - frame.x) / zoom, (parent[1] - frame.y) / zoom];
            if let MouseEvent::CursorMoved { modifiers, .. } = mouse {
                self.desk.move_to(local, modifiers.shift());
                return frame.contains(parent) || self.desk.drag.is_some();
            }
            if !frame.contains(parent) {
                return false;
            }
            // Buttons and wheel events carry no position. Reproject after resize.
            self.desk.cursor = local;
        }
        self.desk.event(event, scale)
    }

    /// Poll the panel and meter feed. Returns whether a redraw is needed.
    pub fn refresh(&mut self) -> bool {
        self.desk.refresh()
    }

    /// Drain queued automation in order before calling back into the host.
    pub fn edits(&mut self) -> Vec<Edit> {
        self.desk.edits()
    }

    /// Clear focus and finish a gesture. Drain edits before discarding the desk.
    pub fn cancel(&mut self) {
        self.desk.cancel();
        self.desk.hover = None;
        self.pointer = None;
    }
}

impl std::fmt::Debug for Console {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Console")
            .field("name", &self.desk.panel.desc.name)
            .field("focus", &self.desk.focus)
            .finish_non_exhaustive()
    }
}
