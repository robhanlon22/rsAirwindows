//! Airwindows console displays. Update envelopes on a new audio window,
//! never on mouse movement, exposure or a host repaint.
mod spectrum;
mod strip;

use crate::canvas::{Canvas, Rect};
use airwindows_panel::Reading;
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
            c.line([x, area.y], [x, area.y + area.h], 1., 0xd5dbdd);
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
        match self {
            Self::None => (),
            Self::Strip(strip) => strip.draw(c, area),
            Self::Dots(history) => {
                c.rect(area, 0x080b0d);
                grid(c, plot, 0x384145);
                history.draw(c, plot, dots);
                legends(
                    c,
                    area,
                    ["6.8k", "720", "230", "120", "80", "60", "50"],
                    DB,
                    "Hz",
                    "dB",
                    0xc2ccce,
                );
            }
            Self::Tone(history, tone) => {
                c.rect(area, 0x080b0d);
                tone.backdrop(c, plot);
                grid(c, plot, 0x384145);
                history.draw(c, plot, |c, column, frame| frame.draw(c, column, blend));
                legends(
                    c,
                    area,
                    DB,
                    ["900", "210", "100", "60", "45", "35", "30"],
                    "dB",
                    "Hz",
                    0xc2ccce,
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
                0xff0000,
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
                rgb([dot * 0.1, dot * 0.33, dot]),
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
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
