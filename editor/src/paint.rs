//! Graphite desk, shared type, scales and controls.
use crate::gpui::{PlatformAtlas, Scene};
use crate::{
    canvas::{Canvas, Rect, Type},
    desk::{Desk, fader_span, fader_y},
    layout::{Control, DISPLAY},
};
use airwindows_dsp::Metadata;

const SURFACE: u32 = 0x1b1f21;
const SILK: u32 = 0xf1f0eb;
const SOFT: u32 = 0xb7bfc1;
const RULE: u32 = 0x596063;
const ORANGE: u32 = 0xff913e;
const BLUE: u32 = 0x79d0f3;
const OFF: u32 = 0x080b0c;

fn readout(desc: &Metadata, id: usize, value: f32) -> String {
    if id == DISPLAY {
        return match value {
            0. => "Peak".into(),
            0.5 => "Slew".into(),
            1. => "Zero".into(),
            x if x < 0.5 => format!("{:.0}% slew", 200. * x),
            x => format!("{:.0}% zero", 200. * x - 100.),
        };
    }
    let param = &desc.params[id];
    if param.name == "Channel/Bus" {
        return match value {
            0. => "Channel".into(),
            0.5 => "Pre".into(),
            1. => "Buss".into(),
            x if x < 0.5 => format!("{:.0}% Ch", 100. - 200. * x),
            x => format!("{:.0}% Bus", 200. * x - 100.),
        };
    }
    if param.name == "Pan" {
        if value == 0.5 {
            return "C".to_string();
        }
        return format!(
            "{:.1} {}",
            (value - 0.5).abs() * 200.,
            if value < 0.5 { "L" } else { "R" }
        );
    }
    let x = f64::from(value);
    let numeric = param.plain(x);
    match desc.unit(id) {
        "Hz" if numeric >= 1000. => format!("{:.2} kHz", numeric / 1000.),
        "Hz" => format!("{numeric:.1} Hz"),
        "dB" => format!("{numeric:.1} dB"),
        "%" if (numeric - numeric.round()).abs() < 0.005 => format!("{numeric:.0}%"),
        "%" => format!("{numeric:.1}%"),
        _ => desc.display(id, x),
    }
}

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

fn dial(
    c: &mut Canvas<'_>,
    area: Rect,
    label: &str,
    value: f32,
    text: &str,
    highlight: bool,
    lamp: Option<(u32, f32)>,
) {
    let [x, _] = area.mid();
    let top = area.y;
    let tint = match label {
        "Freq" | "Highpass" | "Lowpass" | "Crossover" | "Display" => BLUE,
        _ => ORANGE,
    };
    let radius = (area.w * 0.34).min((area.h - 42.) * 0.45).min(40.);
    let center = [x, top + 27. + radius];
    let label = label.to_uppercase();
    let size = if label.len() > 10 { 11. } else { 12. };
    let width = c.width(&label, size, true);
    c.label(
        &label,
        [x, top + 12.],
        size,
        true,
        if highlight { tint } else { SILK },
    );
    if let Some((color, level)) = lamp {
        let light = Rect::new(x - width / 2. - 10., top + 10., 5., 5.);
        c.rect(light, 0x4b504e);
        c.tint(light, color, level.clamp(0., 1.));
    }
    arc(
        c,
        center,
        radius,
        1.,
        1.6,
        if highlight { SILK } else { SOFT },
    );
    arc(c, center, radius, value, 3.25, tint);
    c.line(
        polar(center, radius - 12., value),
        polar(center, radius + 3., value),
        3.1,
        SILK,
    );
    let font_size = if text.len() > 8 { 12. } else { 14. };
    c.label(
        text,
        [x, center[1] + radius * 0.55 + 14.],
        font_size,
        true,
        tint,
    );
}

fn display_labels(c: &mut Canvas<'_>, area: Rect) {
    let [x, _] = area.mid();
    let top = area.y;
    for (offset, label) in [(-42., "Peak"), (0., "Slew"), (42., "Zero")] {
        c.label(label, [x + offset, top + area.h - 8.], 11., false, SOFT);
    }
}

fn fader(
    c: &mut Canvas<'_>,
    ctrl: Control,
    value: f32,
    text: &str,
    highlight: bool,
    lamp: Option<f32>,
) {
    let [x, _] = ctrl.area.mid();
    let y0 = fader_y(ctrl, 1.);
    let y1 = fader_y(ctrl, 0.);
    c.label(
        "FADER",
        [x, ctrl.area.y + 12.],
        12.,
        true,
        if highlight { ORANGE } else { SILK },
    );
    if let Some(level) = lamp {
        let light = Rect::new(
            x - c.width("FADER", 12., true) / 2. - 10.,
            ctrl.area.y + 10.,
            5.,
            5.,
        );
        c.rect(light, 0x4b504e);
        c.tint(light, ORANGE, level.clamp(0., 1.));
    }
    let track = x + 12.;
    c.line([track, y0 - 4.], [track, y1 + 4.], 6., OFF);
    c.line([track + 4., y0 - 4.], [track + 4., y1 + 4.], 0.8, 0x3a4142);
    for i in 0..=20 {
        let y = y1 - fader_span(ctrl) * i as f32 / 20.;
        let major = i % 2 == 0;
        let length = if major { 13. } else { 6. };
        c.line(
            [track - 11. - length, y],
            [track - 11., y],
            1.,
            if major { SOFT } else { RULE },
        );
        if major {
            c.label(&(i * 5).to_string(), [track - 41., y], 11., false, SOFT);
        }
    }
    let y = fader_y(ctrl, value);
    c.rect(Rect::new(track - 20., y - 4., 40., 8.), ORANGE);
    c.rect(Rect::new(track - 20., y - 0.7, 40., 1.4), 0xffc491);
    c.label(
        text,
        [x, ctrl.area.y + ctrl.area.h - 17.],
        15.,
        true,
        ORANGE,
    );
}

impl Desk {
    fn header(&self, c: &mut Canvas<'_>, width: f32) {
        let desc = self.panel.desc;
        for i in 0..3 {
            let x = 22. + i as f32 * 10.;
            c.line([x, 39.], [x + 11., 18.], 5.6, ORANGE);
        }
        let title = desc.name;
        let w = c.width(title, 28., true);
        c.label(title, [68. + w / 2., 28.], 28., true, SILK);
        c.line([84. + w, 17.], [84. + w, 39.], 1., SOFT);
        let vendor = airwindows_dsp::VENDOR;
        let vw = c.width(vendor, 15., false);
        let mut show_vendor = true;
        if let Some(index) = self.active() {
            let id = self.layout.controls[index].id;
            let mut color = SOFT;
            let name = if id == DISPLAY {
                "Display"
            } else {
                desc.params[id].name
            };
            let readout = if let Some(typing) = &self.typing {
                color = if self.invalid { 0xff936f } else { BLUE };
                format!("{typing}▏{}", desc.unit(id))
            } else if id == DISPLAY {
                readout(desc, id, self.blend)
            } else {
                format!(
                    "{}{}{}",
                    desc.display(id, f64::from(self.value(id))),
                    desc.unit_separator(id),
                    desc.unit(id)
                )
            };
            let mut info = format!("{name}    {readout}");
            let mut length = c.width(&info, 14., true);
            if length + w + 123. > width {
                info = readout;
                length = c.width(&info, 14., true);
            }
            show_vendor = length + vw + w + 132. < width;
            c.label(&info, [width - 19. - length / 2., 28.], 14., true, color);
        }
        if show_vendor {
            c.label(vendor, [100. + w + vw / 2., 28.], 15., false, SOFT);
        }
        c.line([16., 55.], [width - 16., 55.], 1., SOFT);
    }

    pub(crate) fn scene(&self, scale: f32, atlas: &dyn PlatformAtlas, fonts: &mut Type) -> Scene {
        let width = self.layout.size.width as f32;
        let height = self.layout.size.height as f32;
        let area = Rect::new(0., 0., width, height);
        let mut c = Canvas::new(area, scale, atlas, fonts);
        self.paint(&mut c);
        c.finish()
    }

    pub(crate) fn paint(&self, c: &mut Canvas<'_>) {
        let size = self.layout.size;
        let width = size.width as f32;
        c.rect(Rect::new(0., 0., width, size.height as f32), SURFACE);
        self.header(c, width);
        self.meter.draw(c, self.layout.meter, self.blend);
        for (i, section) in self.layout.sections.iter().enumerate() {
            let r = section.area;
            let name = section
                .title
                .to_uppercase()
                .chars()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join("\u{200a}");
            let w = c.width(&name, 14., true);
            let left = r.x + 12.;
            let y = r.y + 13.;
            if i > 0 {
                c.line([r.x, r.y + 3.], [r.x, r.y + r.h - 4.], 0.95, 0x8b9395);
            }
            c.label(&name, [left + w / 2., y], 14., true, SILK);
            if left + w + 14. < r.x + r.w - 13. {
                c.line([left + w + 11., y], [r.x + r.w - 13., y], 0.9, 0x92999a);
            }
            for &(row, [x, y]) in &section.labels {
                let label = row.to_uppercase();
                if let Some((a, b)) = label.split_once(' ') {
                    c.label(a, [x, y - 7.], 11., true, SOFT);
                    c.label(b, [x, y + 7.], 11., true, SOFT);
                } else {
                    c.label(&label, [x, y], 11., true, SOFT);
                }
            }
            for j in 1..section.rows {
                let y = r.y + 35. + (r.h - 35.) * j as f32 / section.rows as f32 - 3.;
                c.line([left, y], [r.x + r.w - 12., y], 0.8, RULE);
            }
        }
        for (i, &ctrl) in self.layout.controls.iter().enumerate() {
            let active = Some(i) == self.active();
            let value = self.value(ctrl.id);
            let text = readout(self.panel.desc, ctrl.id, value);
            let lamp = ctrl.lamp.map(|idx| self.lights[idx]);
            if ctrl.fader {
                fader(c, ctrl, value, &text, active, lamp);
            } else {
                let indicator = if self.panel.desc.name == "ConsoleHChannel" && ctrl.label == "Pan"
                {
                    // The H channel's pan indicator crossfades squared red
                    // and green. Buss pan indicators instead show clipping.
                    let red = (value.powi(2) * 255.).round() as u32;
                    let green = ((1. - value).powi(2) * 255.).round() as u32;
                    Some((red << 16 | green << 8, 1.))
                } else {
                    lamp.map(|level| (ORANGE, level))
                };
                dial(c, ctrl.area, ctrl.label, value, &text, active, indicator);
                if ctrl.id == DISPLAY {
                    display_labels(c, ctrl.area);
                }
            }
            if Some(i) == self.focus {
                let [x, _] = ctrl.area.mid();
                let y = ctrl.area.y + ctrl.area.h - 5.;
                c.line([x - 12., y], [x + 12., y], 2., BLUE);
            }
        }
    }
}
