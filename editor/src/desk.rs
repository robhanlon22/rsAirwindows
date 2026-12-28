use crate::baseview::{Event, MouseButton, MouseEvent, ScrollDelta, WindowEvent};
use crate::{
    layout::{Control, DISPLAY, Layout},
    meter::Meter,
};
use airwindows_panel::{Edit, Panel};
use keyboard_types::{Key, KeyState, KeyboardEvent, NamedKey};
use std::time::{Duration, Instant};

// Keep subpixel precision until both the parent's scale and the desk's
// local origin have been removed. Baseview supplies physical f64 positions.
fn local([x, y]: [f64; 2], origin: [f32; 2], scale: f32, zoom: f32) -> [f32; 2] {
    let axis =
        |v: f64, start: f32| ((v / f64::from(scale) - f64::from(start)) / f64::from(zoom)) as f32;
    [axis(x, origin[0]), axis(y, origin[1])]
}

struct Drag {
    index: usize,
    raw: f32,
    sent: bool,
    relative: bool,
}

/// Visible effects of pointer motion on a console. Compare snapshots around
/// a move or exit to decide whether the parent needs to repaint the desk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerState {
    control: Option<(usize, f32)>,
    detail: bool,
}

pub(crate) struct Desk {
    pub(crate) panel: Panel,
    pub(crate) layout: Layout,
    pub(crate) meter: Meter,
    pub(crate) lights: [f32; 4],
    pub(crate) focus: Option<usize>,
    keyboard_focus: bool,
    hover: Option<usize>,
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
        let meter = Meter::new(panel.desc.name, layout.meter, layout.zoom);
        let values = (0..panel.desc.params.len()).map(&panel.value).collect();
        Self {
            panel,
            layout,
            meter,
            values,
            blend: 0.25,
            lights: [0.; 4],
            focus: None,
            keyboard_focus: false,
            hover: None,
            cursor: [-1.; 2],
            click: None,
            drag: None,
            typing: None,
            invalid: false,
            edits: Vec::new(),
        }
    }

    pub(crate) fn resize(&mut self, size: Size) {
        if self.layout.size == size {
            return;
        }
        let next = Layout::at(self.panel.desc, size);
        // Close the old gesture before its target moves or disappears.
        // Keyboard order is stable across all nonempty arrangements.
        self.end();
        self.hover = None;
        self.click = None;
        self.cursor = [-1.; 2];
        if next.controls.is_empty() {
            self.cancel();
        }
        self.meter.resize(next.meter, next.zoom);
        self.layout = next;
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
        if let Some((mut lights, changed)) = self.meter.drain(&mut self.panel.reader) {
            if matches!(
                self.panel.desc.name,
                "ConsoleHChannel" | "ConsoleHPre" | "ConsoleX2Channel" | "ConsoleX2Pre"
            ) {
                lights[1] = 1. - lights[1];
            }
            dirty |= changed || lights != self.lights;
            self.lights = lights;
        }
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

    pub(crate) fn detail_visible(&self) -> bool {
        self.layout.zoom < 0.875
            && (self.hover.is_some()
                || self.drag.is_some()
                || self.typing.is_some()
                || self.keyboard_focus)
    }

    pub(crate) fn pointer_state(&self) -> PointerState {
        PointerState {
            // Display is a local X3 control. Its drags produce no host edits.
            control: self
                .active()
                .map(|i| (i, self.value(self.layout.controls[i].id))),
            detail: self.detail_visible(),
        }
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
        self.hover = None;
        self.keyboard_focus = false;
        self.typing = None;
        self.invalid = false;
        self.click = None;
    }

    fn begin(&mut self, reset: bool, fine: bool) {
        self.end();
        self.keyboard_focus = false;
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
                self.meter = Meter::new(self.panel.desc.name, self.layout.meter, self.layout.zoom);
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
        self.keyboard_focus = false;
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
        if self.layout.controls.is_empty()
            || self.drag.is_some()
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
            self.keyboard_focus = true;
            self.typing = None;
            self.invalid = false;
            return true;
        }
        let Some(index) = self.focus else {
            return false;
        };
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
                    if let Some(value) = crate::units::parse(self.panel.desc, id, text) {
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
                if id != DISPLAY
                    && crate::units::accepts(
                        self.panel.desc,
                        id,
                        self.typing.as_deref().unwrap_or(""),
                        s,
                    ) =>
            {
                let text = self.typing.get_or_insert_default();
                text.extend(s.chars().take(12usize.saturating_sub(text.len())));
                self.invalid = false;
            }
            _ => return false,
        }
        self.hover = None;
        self.keyboard_focus = self.focus.is_some();
        true
    }

    pub(crate) fn event(&mut self, event: &Event, scale: f32) -> bool {
        match event {
            Event::Mouse(MouseEvent::CursorMoved {
                position,
                modifiers,
            }) => {
                self.move_to(
                    local([position.x, position.y], [0.; 2], scale, self.layout.zoom),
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
    control.area.h - 2. * (control.area.h * 0.285).min(32.)
}
pub(crate) fn fader_y(control: Control, value: f32) -> f32 {
    control.area.mid()[1] + (0.5 - value) * fader_span(control)
}

use crate::{Canvas, Rect};
use airwindows_panel::Size;

/// A stateful console desk for a parent-owned GPUI scene and event loop.
pub struct Console {
    // Painting and input can be the first callback after a parent resize.
    // They share one cached layout, including in the shared (&self) draw API.
    desk: std::cell::RefCell<Desk>,
    pointer: Option<[f64; 2]>,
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
            desk: std::cell::RefCell::new(Desk::new(panel)),
            pointer: None,
        })
    }

    /// Preferred logical size before the parent assigns its own rectangle.
    pub fn size(&self) -> Size {
        crate::layout::size(self.desk.borrow().panel.desc)
    }

    fn size_in(area: Rect) -> Option<Size> {
        if !area.x.is_finite()
            || !area.y.is_finite()
            || !(64.0..=16384.).contains(&area.w)
            || !(64.0..=16384.).contains(&area.h)
        {
            return None;
        }
        Some(Size {
            width: area.w.round() as u32,
            height: area.h.round() as u32,
        })
    }

    /// Reflow the desk in the parent logical rectangle and clip to its edges.
    pub fn paint(&self, canvas: &mut Canvas<'_>, area: Rect) {
        let mut desk = self.desk.borrow_mut();
        if let Some(size) = Self::size_in(area) {
            desk.resize(size);
            canvas.desk(area, desk.layout.zoom, |c| desk.paint(c));
        } else {
            desk.cancel();
        }
    }

    /// Route a baseview event. Scale is physical pixels per parent logical unit.
    /// Forward moves and releases outside the desk too, so drags can finish.
    /// Returns whether the desk handled the event. Tab past either end
    /// releases focus and returns false so the parent can continue navigation.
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
            self.desk.get_mut().hover = None;
            return true;
        }
        if matches!(
            event,
            Event::Mouse(MouseEvent::ButtonReleased {
                button: MouseButton::Left,
                ..
            })
        ) {
            let desk = self.desk.get_mut();
            return desk.drag.is_some() && desk.event(event, scale);
        }
        let Some(size) = Self::size_in(area) else {
            self.cancel();
            return false;
        };
        if !scale.is_finite() || scale <= 0. {
            return false;
        }
        let desk = self.desk.get_mut();
        desk.resize(size);
        if let Event::Keyboard(key) = event
            && key.state == KeyState::Down
            && key.key == Key::Named(NamedKey::Tab)
            && !key.modifiers.ctrl()
            && !key.modifiers.meta()
            && desk.drag.is_none()
            && let Some(i) = desk.focus
            && if key.modifiers.shift() {
                i == 0
            } else {
                i + 1 == desk.layout.controls.len()
            }
        {
            desk.cancel();
            return false;
        }
        let zoom = desk.layout.zoom;
        if let Event::Mouse(mouse) = event {
            if let MouseEvent::CursorMoved { position, .. } = mouse {
                self.pointer = Some([position.x, position.y]);
            }
            let Some(pointer) = self.pointer else {
                return false;
            };
            let parent = local(pointer, [0.; 2], scale, 1.);
            let local = local(pointer, [area.x, area.y], scale, zoom);
            if let MouseEvent::CursorMoved { modifiers, .. } = mouse {
                desk.move_to(local, modifiers.shift());
                return area.contains(parent) || desk.drag.is_some();
            }
            if !area.contains(parent) {
                return false;
            }
            // Buttons and wheel events carry no position. Reproject after resize.
            desk.cursor = local;
        }
        desk.event(event, scale)
    }

    /// Compare before and after forwarding a pointer move or exit, including
    /// moves outside the desk. The event's return value only reports handling.
    pub fn pointer_state(&self) -> PointerState {
        self.desk.borrow().pointer_state()
    }

    /// Poll the panel and meter feed. Returns whether a redraw is needed.
    pub fn refresh(&mut self) -> bool {
        self.desk.get_mut().refresh()
    }

    /// Drain queued automation in order before calling back into the host.
    pub fn edits(&mut self) -> Vec<Edit> {
        self.desk.get_mut().edits()
    }

    /// Clear focus and finish a gesture. Drain edits before discarding the desk.
    pub fn cancel(&mut self) {
        self.desk.get_mut().cancel();
        self.pointer = None;
    }
}

impl std::fmt::Debug for Console {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Console")
            .field("name", &self.desk.borrow().panel.desc.name)
            .field("focus", &self.desk.borrow().focus)
            .finish_non_exhaustive()
    }
}
