//! Desk type, scales and controls. Live measurements keep their own colors.
use crate::Palette;
use crate::gpui::{PlatformAtlas, Scene, WindowAppearance};
use crate::units::{entry_unit, readout};
use crate::{
    canvas::{Canvas, Rect, Type},
    desk::{Desk, fader_y},
    layout::Control,
};

fn arc(c: &mut Canvas<'_>, origin: [f32; 2], radius: f32, end: f32, width: f32, color: u32) {
    let count = (72. * end).ceil() as usize;
    if count == 0 {
        return;
    }
    c.stroke(
        (0..=count).map(|i| polar(origin, radius, end * i as f32 / count as f32)),
        width,
        color,
    );
}

fn polar([x, y]: [f32; 2], radius: f32, value: f32) -> [f32; 2] {
    let angle = ((value - 0.5) * 246.).to_radians();
    [x + radius * angle.sin(), y - radius * angle.cos()]
}

impl Canvas<'_> {
    /// Center of the formatted value in [`Self::dial`], in logical units.
    /// Use this for text entry, menu indicators and pointer hit testing.
    pub fn dial_value_center(area: Rect) -> [f32; 2] {
        Dial::new(area).readout
    }

    /// Paint a console knob with a normalized value and a formatted readout.
    /// Allow at least 70 by 90 logical units and enough width for both strings.
    pub fn dial(&mut self, area: Rect, label: &str, text: &str, value: f32, active: bool) {
        if area.w > 0. && area.h > 42. && value.is_finite() {
            self.clip(area, |c| {
                dial(c, area, label, value.clamp(0., 1.), text, active, None);
            });
        }
    }
}

fn fit_text(c: &mut Canvas<'_>, text: &str, width: f32, mut size: f32) -> f32 {
    while size > 9. && c.width(text, size, true) > width {
        size -= 1.;
    }
    size
}

fn short_label<'a>(c: &mut Canvas<'_>, label: &'a str, size: f32, width: f32) -> &'a str {
    if c.width(label, size, true) <= width {
        return label;
    }
    match label {
        "Expansion/Compression" | "Exp / Comp" => "Exp/Cmp",
        "Compression" => "Comp",
        "Threshold" => "Thresh",
        "Release" => "Rel",
        "Attack" => "Atk",
        "Highpass" => "HP",
        "Lowpass" => "LP",
        "Crossover" => "Xover",
        "Tape Drive" => "Tape",
        "HP depth" => "HP D",
        "LP depth" => "LP D",
        _ => label,
    }
}

#[derive(Clone, Copy)]
struct Lamp {
    color: u32,
    level: f32,
    clip: bool,
}

fn lamp(c: &mut Canvas<'_>, [x, y]: [f32; 2], light: Option<Lamp>) {
    if let Some(Lamp { color, level, clip }) = light {
        let rect = Rect::new(x - 3., y - 3., 6., 6.);
        c.rect(rect, if c.colors.dark { 0x393f40 } else { 0xc7cdd0 });
        c.tint(rect, color, level.clamp(0., 1.));
        if clip && level > 0. {
            // A cap is still visible when the red tint is faint.
            c.rect(Rect::new(x - 4., y - 6., 8., 2.), c.colors.ink);
        }
    }
}

fn tones(colors: Palette, label: &str, active: bool) -> (u32, u32) {
    match label.rsplit(' ').next() {
        _ if active => (colors.focus, colors.focus),
        Some("Freq" | "Frequency" | "Highpass" | "Lowpass" | "Crossover" | "Display") => {
            (colors.frequency, colors.frequency)
        }
        _ => (colors.accent, colors.fill),
    }
}

struct Dial {
    center: [f32; 2],
    radius: f32,
    label: [f32; 2],
    readout: [f32; 2],
}

impl Dial {
    fn new(area: Rect) -> Self {
        let [x, y] = area.mid();
        let compact = area.h < 78.;
        let pad = if compact { 15. } else { 21. };
        let radius = (area.w * 0.38)
            .min((area.h / 2. - pad) * 1.08)
            .clamp(5., 54.);
        let center = [x, y + radius * 0.18];
        let gap = if compact { 9. } else { 13. };
        Self {
            center,
            radius,
            label: [x, center[1] - radius - gap],
            readout: [x, center[1] + radius * 0.55 + gap],
        }
    }
}

fn dial(
    c: &mut Canvas<'_>,
    area: Rect,
    label: &str,
    value: f32,
    text: &str,
    highlight: bool,
    light: Option<Lamp>,
) {
    let (tint, fill) = tones(c.colors, label, highlight);
    let compact = area.h < 78.;
    let geometry = Dial::new(area);
    let center = geometry.center;
    let radius = geometry.radius;
    if !label.is_empty() {
        let size = if compact { 12. } else { 13. };
        let label = short_label(c, label, size, area.w - 5.);
        let label_size = fit_text(c, label, area.w - 4., size);
        c.label(
            label,
            geometry.label,
            label_size,
            true,
            if highlight { tint } else { c.colors.ink },
        );
    }
    let stroke = (radius * 0.115).clamp(1.75, 4.);
    arc(c, center, radius, 1., 1.5, c.colors.track);
    arc(c, center, radius, value, stroke, fill);
    c.line(
        polar(center, radius * 0.58, value),
        polar(center, radius + 2., value),
        stroke.min(3.),
        c.colors.ink,
    );
    lamp(c, center, light);
    let font_size = fit_text(c, text, area.w - 4., if compact { 12. } else { 14. });
    c.label(text, geometry.readout, font_size, true, tint);
}

fn strip(
    c: &mut Canvas<'_>,
    ctrl: Control,
    value: f32,
    text: &str,
    highlight: bool,
    light: Option<Lamp>,
) {
    let area = ctrl.area;
    let (color, fill) = tones(c.colors, ctrl.label, highlight);
    let inset = if area.w < 144. { 4. } else { 8. };
    let left = area.x + inset;
    let right = area.x + area.w - inset;
    let offset = if light.is_some() { 11. } else { 0. };
    let size = if area.h < 21. || area.w < 144. {
        10.
    } else {
        12.
    };
    let y = (area.mid()[1] - 3.).max(area.y + size / 2.);
    let w = c.width(ctrl.label, size, true);
    lamp(c, [left + 3., y], light);
    c.label(
        ctrl.label,
        [left + offset + w / 2., y],
        size,
        true,
        if highlight { color } else { c.colors.ink },
    );
    let height = fit_text(c, text, right - left - w - offset - 4., size);
    let width = c.width(text, height, true);
    c.label(text, [right - width / 2., y], height, true, color);
    let y = (y + size * 0.8).min(area.y + area.h - 2.);
    let x = left + (right - left) * value;
    c.line([left, y], [right, y], 1., c.colors.track);
    c.line([left, y], [x, y], 2., fill);
    c.line([x, y - 2.], [x, y + 2.], 2., c.colors.ink);
}

fn fader(
    c: &mut Canvas<'_>,
    ctrl: Control,
    value: f32,
    text: &str,
    highlight: bool,
    light: Option<Lamp>,
    marks: &[(f32, &str)],
) {
    let area = ctrl.area;
    let [x, _] = area.mid();
    let y0 = fader_y(ctrl, 1.);
    let y1 = fader_y(ctrl, 0.);
    let labels = area.w >= 82.;
    let track = x + if labels { 13. } else { 5. };
    let height = fit_text(c, text, area.w - 3., 14.);
    let (color, fill) = tones(c.colors, ctrl.label, highlight);
    c.label(text, [x, area.y + area.h - 10.], height, true, color);
    if !ctrl.label.is_empty() {
        c.label(
            "Fader",
            [x, area.y + 10.],
            13.,
            true,
            if highlight {
                c.colors.focus
            } else {
                c.colors.ink
            },
        );
    }
    lamp(c, [track, area.y + 10.], light);
    c.line([track, y0], [track, y1], 5., c.colors.track);
    for &(pos, label) in marks {
        let y = fader_y(ctrl, pos);
        let reference = label == "0";
        let color = if reference {
            c.colors.ink
        } else {
            c.colors.secondary
        };
        let length = if reference { 17. } else { 9. };
        c.line([track - 9. - length, y], [track - 9., y], 1., color);
        if labels {
            c.label(label, [track - 37., y], 11., reference, color);
        }
    }
    let y = fader_y(ctrl, value);
    c.rect(Rect::new(track - 16., y - 3., 32., 6.), fill);
}

impl Desk {
    fn entry(&self, ctrl: Control, typing: &str, colors: Palette) -> (String, u32) {
        let unit = if typing.ends_with('%') {
            ""
        } else {
            entry_unit(self.panel.desc, ctrl.id)
        };
        (
            format!("{}{typing}▏{unit}", if self.invalid { "! " } else { "" }),
            if self.invalid {
                colors.error
            } else {
                colors.focus
            },
        )
    }

    // At strip sizes the knobs can be much smaller than a readable label.
    // Keep one readout at normal type size, away from the active control.
    fn detail(&self, c: &mut Canvas<'_>, ctrl: Control) {
        let bounds = self.bounds();
        let desc = self.panel.desc;
        let zoom = self.layout.zoom;
        let font = 12. / zoom;
        let padding = 6. / zoom;
        let (value, color) = if let Some(typing) = &self.typing {
            self.entry(ctrl, typing, c.colors)
        } else {
            (readout(desc, ctrl.id, self.value(ctrl.id)), c.colors.focus)
        };
        let value_w = c.width(&value, font, true);
        let names = desc
            .params
            .get(ctrl.id)
            .map_or(["Display"; 2], |p| [p.name, p.short_name]);
        let (name, width) = names
            .into_iter()
            .map(|name| (name, c.width(name, font, true)))
            .find(|&(_, w)| w + value_w + 4. * padding <= bounds.w)
            .unwrap_or(("", 0.));
        let left = if width > 0. { width + 2. * padding } else { 0. };
        let w = left + value_w + 2. * padding;
        let h = font + 2. * padding;
        let x = (bounds.w - w) / 2.;
        let y = if ctrl.area.mid()[1] < bounds.h / 2. {
            bounds.h - h
        } else {
            0.
        };
        c.rect(Rect::new(x, y, w, h), c.colors.well);
        if width > 0. {
            c.label(
                name,
                [x + padding + width / 2., y + h / 2.],
                font,
                true,
                c.colors.ink,
            );
        }
        c.label(
            &value,
            [x + left + padding + value_w / 2., y + h / 2.],
            font,
            true,
            color,
        );
    }

    pub(crate) fn scene(
        &self,
        scale: f32,
        atlas: &dyn PlatformAtlas,
        fonts: &mut Type,
        appearance: WindowAppearance,
    ) -> Scene {
        let area = self.bounds();
        let mut c = Canvas::new(
            area,
            scale * self.layout.zoom,
            atlas,
            fonts,
            Palette::cobalt(appearance),
        );
        self.paint(&mut c);
        c.finish()
    }

    fn bounds(&self) -> Rect {
        let layout = &self.layout;
        Rect::new(
            0.,
            0.,
            layout.size.width as f32 / layout.zoom,
            layout.size.height as f32 / layout.zoom,
        )
    }

    fn indicator(&self, ctrl: Control, value: f32, dark: bool) -> Option<Lamp> {
        if self.panel.desc.name == "ConsoleHChannel" && ctrl.label == "Pan" {
            // H's pan lamp crossfades squared red and green. The Buss
            // versions instead show the signal lost to clipping.
            let red = (value.powi(2) * 255.).round() as u32;
            let green = ((1. - value).powi(2) * 255.).round() as u32;
            Some(Lamp {
                color: red << 16 | green << 8,
                level: 1.,
                clip: false,
            })
        } else {
            ctrl.lamp.map(|idx| {
                let level = self.lights[idx];
                let clip = ctrl.label == "Pan" || (ctrl.label == "Tape Drive" && level >= 1.);
                let (warning, signal) = if dark {
                    (0xff584b, 0x90e3bb)
                } else {
                    (0xbc1725, 0x006345)
                };
                Lamp {
                    color: if clip { warning } else { signal },
                    level,
                    clip,
                }
            })
        }
    }

    pub(crate) fn paint(&self, c: &mut Canvas<'_>) {
        c.rect(self.bounds(), c.colors.surface);
        self.meter.draw(c, self.layout.meter, self.blend);
        let active = self.active();
        let compact = self.layout.zoom < 0.875 && self.inspecting();
        let desc = self.panel.desc;
        for section in &self.layout.sections {
            let r = section.area;
            let x = r.mid()[0];
            let y = r.y + 15.;
            let current = active
                .map(|i| self.layout.controls[i])
                .filter(|ctrl| r.contains(ctrl.area.mid()));
            let (title, color) =
                if let (Some(ctrl), Some(typing), false) = (current, &self.typing, compact) {
                    self.entry(ctrl, typing, c.colors)
                } else {
                    (
                        section.title.to_uppercase(),
                        if current.is_some() {
                            c.colors.ink
                        } else {
                            c.colors.secondary
                        },
                    )
                };
            let font = fit_text(c, &title, r.w - 10., 13.);
            c.clip(r, |c| c.label(&title, [x, y], font, true, color));
        }
        for (i, &ctrl) in self.layout.controls.iter().enumerate() {
            let highlight = Some(i) == active;
            let value = self.value(ctrl.id);
            let text = readout(desc, ctrl.id, value);
            let light = self.indicator(ctrl, value, c.colors.dark);
            c.clip(ctrl.area, |c| {
                if ctrl.fader {
                    fader(c, ctrl, value, &text, highlight, light, &self.layout.marks);
                } else if ctrl.strip {
                    strip(c, ctrl, value, &text, highlight, light);
                } else {
                    dial(c, ctrl.area, ctrl.label, value, &text, highlight, light);
                }
                if Some(i) == self.focus {
                    let area = ctrl.area;
                    let mark = if ctrl.strip {
                        Rect::new(area.x, area.y + 1., 3., area.h - 2.)
                    } else {
                        Rect::new(
                            area.x + area.w * 0.2,
                            area.y + area.h - 3.,
                            area.w * 0.6,
                            3.,
                        )
                    };
                    c.rect(mark, c.colors.focus);
                }
            });
        }
        if compact && let Some(i) = active {
            self.detail(c, self.layout.controls[i]);
        }
    }
}
