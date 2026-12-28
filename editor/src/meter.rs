//! Airwindows console displays. Update envelopes on a new audio window,
//! never on mouse movement, exposure or a host repaint.
mod spectrum;
mod strip;

use crate::canvas::{Canvas, Rect};
use airwindows_panel::{Reader, Reading};
use spectrum::{Column, Tone};
use strip::Strip;

fn edge(area: Rect) -> f32 {
    if area.w >= 180. && area.h >= 40. {
        38.
    } else {
        0.
    }
}

fn plot_width(area: Rect, zoom: f32) -> f32 {
    (area.w - edge(area) * 2.) * zoom
}
const LEVELS: [f32; 7] = [60., 101.02, 130.02, 150.2, 164.9, 175.2, 182.5];
const DB: [&str; 7] = ["−6", "−12", "−18", "−24", "−30", "−36", "−42"];

fn rgb([r, g, b]: [f32; 3]) -> u32 {
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
    byte(r) << 16 | byte(g) << 8 | byte(b)
}

// Keep hue and channel ratios. On white, attenuate bright greens more
// than blues so the overlaid traces stay distinct from the paper.
fn ink(color: u32, dark: bool) -> u32 {
    if dark {
        return color;
    }
    let [_, r, g, b] = color.to_be_bytes();
    let brightness = (f32::from(r) + 2. * f32::from(g) + f32::from(b)) / (4. * 255.);
    let scale = (0.78 - 0.38 * brightness) / 255.;
    rgb([r, g, b].map(|byte| f32::from(byte) * scale))
}

// A fading emitter approaches black. On light paper the same envelope
// must instead fade into white, without reversing red and green.
fn emission(channels: [f32; 3], dark: bool) -> u32 {
    if dark {
        return rgb(channels);
    }
    let value = channels.map(|v| v.clamp(0., 1.));
    let level = value.into_iter().fold(0., f32::max);
    rgb(value.map(|v| 1. - level + 0.54 * v))
}

fn clip(dark: bool) -> u32 {
    if dark { 0xff0000 } else { 0xc61724 }
}

fn zero(x: f32) -> f32 {
    (x.sqrt() * 6. - 6.).min(192.)
}

#[derive(Debug)]
pub(crate) enum Meter {
    None,
    Strip(Box<Strip>),
    Dots(History<Reading>),
    Tone(History<Column>, Box<Tone>),
}

#[derive(Debug)]
pub(super) struct History<T> {
    columns: Vec<T>,
    cursor: usize,
}

impl<T: Copy + Default> History<T> {
    fn new(width: f32) -> Self {
        Self {
            columns: vec![T::default(); (width as usize).clamp(1, 5150)],
            cursor: 0,
        }
    }

    fn resize(&mut self, width: f32) {
        let width = (width as usize).clamp(1, 5150);
        let old = self.columns.len();
        if width == old {
            return;
        }
        // Preserve the most recent measurements and leave the write head
        // where it was if it still fits on the screen.
        let cursor = self.cursor % width;
        let mut columns = vec![T::default(); width];
        for age in 1..=old.min(width) {
            columns[(cursor + width - age) % width] = self.columns[(self.cursor + old - age) % old];
        }
        self.cursor = cursor;
        self.columns = columns;
    }

    fn push(&mut self, frame: T) {
        self.columns[self.cursor] = frame;
        self.cursor = (self.cursor + 1) % self.columns.len();
    }

    fn draw(&self, c: &mut Canvas<'_>, area: Rect, paint: impl Fn(&mut Canvas<'_>, Rect, T)) {
        c.clip(area, |c| {
            let step = area.w / self.columns.len() as f32;
            for (i, &frame) in self.columns.iter().enumerate() {
                let x = area.x + i as f32 * step;
                paint(c, Rect::new(x, area.y, step, area.h), frame);
            }
            let x = area.x + self.cursor as f32 * step;
            c.line([x, area.y], [x, area.y + area.h], 1., c.colors.ink);
        });
    }
}

impl Meter {
    pub(crate) fn new(name: &str, area: Rect, zoom: f32) -> Self {
        match name {
            "ConsoleR" | "ConsoleRMono" => Self::None,
            "ConsoleXChannel" | "ConsoleXPre" | "ConsoleXBuss" => Self::Strip(Box::default()),
            "ConsoleX3" | "ConsoleX3Mono" => {
                Self::Tone(History::new(plot_width(area, zoom)), Box::default())
            }
            _ => Self::Dots(History::new(plot_width(area, zoom))),
        }
    }

    pub(crate) fn resize(&mut self, area: Rect, zoom: f32) {
        let width = plot_width(area, zoom);
        match self {
            Self::Dots(history) => history.resize(width),
            Self::Tone(history, _) => history.resize(width),
            Self::None | Self::Strip(_) => (),
        }
    }

    /// Advance every envelope, but only compare the strip and lamps once per
    /// batch. The history plots move their write head even during silence.
    pub(crate) fn drain(&mut self, reader: &mut Reader) -> Option<([f32; 4], bool)> {
        let mut before = None;
        let mut lights = None;
        reader.drain(|reading| {
            if lights.is_none()
                && let Self::Strip(strip) = self
            {
                before = Some(strip.colors());
            }
            self.push(reading);
            lights = Some(reading.lights);
        });
        let lights = lights?;
        let changed = match self {
            Self::None => return None,
            Self::Strip(strip) => Some(strip.colors()) != before,
            Self::Dots(_) | Self::Tone(..) => true,
        };
        Some((lights, changed))
    }

    pub(crate) fn push(&mut self, reading: Reading) {
        match self {
            Self::None => (),
            Self::Strip(strip) => strip.push(reading),
            Self::Dots(history) => history.push(reading),
            Self::Tone(history, tone) => history.push(tone.push(reading)),
        }
    }

    pub(crate) fn draw(&self, c: &mut Canvas<'_>, area: Rect, blend: f32) {
        let edge = edge(area);
        let plot = Rect::new(area.x + edge, area.y, area.w - edge * 2., area.h);
        let (paper, rule, label) = if c.colors.dark {
            (0x080b0d, 0x384145, 0xc2ccce)
        } else {
            (c.colors.well, 0xc1c8cd, c.colors.secondary)
        };
        match self {
            Self::None => (),
            Self::Strip(strip) => strip.draw(c, area),
            Self::Dots(history) => {
                c.rect(area, paper);
                grid(c, plot, rule);
                history.draw(c, plot, dots);
                legends(
                    c,
                    area,
                    ["6.8k", "720", "230", "120", "80", "60", "50"],
                    DB,
                    "Hz",
                    "dB",
                    label,
                );
            }
            Self::Tone(history, tone) => {
                c.rect(area, paper);
                tone.backdrop(c, plot);
                grid(c, plot, rule);
                history.draw(c, plot, |c, column, frame| frame.draw(c, column, blend));
                legends(
                    c,
                    area,
                    DB,
                    ["900", "210", "100", "60", "45", "35", "30"],
                    "dB",
                    "Hz",
                    label,
                );
            }
        }
    }
}

fn grid(c: &mut Canvas<'_>, area: Rect, color: u32) {
    for position in LEVELS {
        let y = area.y + area.h * position / 200.;
        c.line([area.x, y], [area.x + area.w, y], 0.65, color);
    }
}

fn legends(
    c: &mut Canvas<'_>,
    area: Rect,
    left: [&str; 7],
    right: [&str; 7],
    a: &str,
    b: &str,
    color: u32,
) {
    if edge(area) == 0. {
        return;
    }
    for (x, unit, labels) in [(area.x + 19., a, left), (area.x + area.w - 19., b, right)] {
        c.label(unit, [x, area.y + 11.], 11., true, color);
        let mut last = area.y + 11.;
        for (y, label) in LEVELS.into_iter().zip(labels) {
            // Thin the labels on short displays. Moving a label to make
            // it fit can put it on a different grid line.
            let tick = area.y + area.h * y / 200.;
            if tick >= last + 9. && tick <= area.y + area.h - 5. {
                c.label(label, [x, tick], 10., true, color);
                last = tick;
            }
        }
    }
}

fn hue(h: f32, saturation: f32) -> u32 {
    let channel = |offset: f32| {
        let angle = (h * 6. + offset) % 6.;
        1. - saturation * angle.min(4. - angle).clamp(0., 1.)
    };
    rgb([channel(5.), channel(3.), channel(1.)])
}

fn dots(c: &mut Canvas<'_>, area: Rect, frame: Reading) {
    let scale = area.h / 200.;
    for i in 0..2 {
        let rms = frame.rms[i];
        let peak = frame.peak[i] * 200.;
        let slew = frame.slew[i].sqrt() * 300.;
        let dot = 5. * rms * rms;
        if peak > 196. {
            let excess = (peak - 196.).min(196.) * scale;
            c.rect(
                Rect::new(area.x, area.y + area.h - excess, area.w, excess),
                clip(c.colors.dark),
            );
        }
        if rms > 0. {
            let y = (zero(frame.zero[i]).max(0.).sqrt() * 14.142 + 26.).min(199.);
            c.rect(
                Rect::new(
                    area.x,
                    area.y + y * scale,
                    (rms * 1.618 + 1.) * area.w,
                    (8. * rms * scale).max(1.),
                ),
                emission([dot * 0.1, dot * 0.33, dot], c.colors.dark),
            );
        }
        if peak > 1. && peak < 196. {
            let difference = slew - peak;
            let h = 0.25 + difference * difference.abs() * 0.000073;
            // Upstream's negative-hue branch goes straight to violet.
            let color = if slew > 196. {
                0xffffff
            } else {
                hue(
                    if h < 0. { 0.69 } else { h.min(0.47) },
                    1. - (h - 0.47).clamp(0., 1.),
                )
            };
            let h = (dot * scale).max(1.).max(frame.peak[i] * 4. * scale);
            c.rect(
                Rect::new(
                    area.x,
                    area.y + (200. - peak) * scale,
                    (rms * 1.618 + 1.) * area.w,
                    h,
                ),
                ink(color, c.colors.dark),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_strips_decay_to_their_own_paper_without_reversing_hue() {
        for dark in [false, true] {
            let paper = if dark { 0 } else { 0xffffff };
            assert_eq!(emission([0.; 3], dark), paper);
            for channel in 0..3 {
                let mut previous = 0;
                for step in 1..=64 {
                    let mut light = [0.; 3];
                    light[channel] = step as f32 / 64.;
                    let cell = emission(light, dark).to_be_bytes();
                    let strength = cell[channel + 1] - cell[(channel + 1) % 3 + 1];
                    assert!(strength > previous);
                    previous = strength;
                }
            }
        }
    }

    #[test]
    fn changing_width_keeps_the_newest_columns_in_write_order() {
        let mut history = History::new(5.);
        for i in 1..=8 {
            history.push(i);
        }
        history.resize(3.);
        assert_eq!(history.columns, [6, 7, 8]);
        history.push(9);
        history.resize(7.);
        assert_eq!(history.cursor, 1);
        assert_eq!(history.columns, [9, 0, 0, 0, 0, 7, 8]);
        history.push(10);
        history.resize(2.);
        assert_eq!(history.columns, [9, 10]);
    }

    #[test]
    fn history_overwrites_at_display_width_and_has_the_original_cap() {
        let mut history = History::new(3.);
        for i in 1..=4 {
            history.push(i);
        }
        assert_eq!(history.columns, [4, 2, 3]);
        assert_eq!(history.cursor, 1);
        assert_eq!(History::<u8>::new(7000.).columns.len(), 5150);
    }

    #[test]
    fn hue_uses_the_whole_green_to_violet_arc() {
        assert_eq!(hue(0., 1.), 0xff0000);
        assert_eq!(hue(1. / 3., 1.), 0x00ff00);
        assert_eq!(hue(2. / 3., 1.), 0x0000ff);
    }
}
