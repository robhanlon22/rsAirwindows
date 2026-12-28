//! ConsoleX's 33 by 4, centre-out colour strip.
use super::{Canvas, Reading, Rect, emission, zero};
use std::{cell::Cell, f32::consts::PI};

#[derive(Debug)]
pub(crate) struct Strip {
    // Each column has a centre and an edge RGB triple, mirrored vertically.
    data: [[[f32; 3]; 2]; 33],
    dark: Cell<bool>,
}

impl Default for Strip {
    fn default() -> Self {
        Self {
            data: [[[0.; 3]; 2]; 33],
            dark: Cell::new(true),
        }
    }
}

impl Strip {
    pub(super) fn push(&mut self, f: Reading) {
        // Red and green decay together. Blue lingers longer in both rows.
        for [middle, edge] in &mut self.data {
            for i in 0..3 {
                middle[i] *= if i == 2 { 0.98 } else { 0.92 };
                edge[i] *= if i == 2 { 0.97 } else { 0.91 };
            }
        }
        let hype = 0.618_034;
        let rms = (f.rms[0] * f.rms[1]).sqrt();
        for i in 0..2 {
            let peak = (f.peak[i] * 200.).min(197.);
            let slew = f.slew[i].sqrt() * 300.;
            let gap = zero(f.zero[i]);
            let step = (f.peak[i] * 16.).min(16.) as usize;
            let column = if i == 0 { 16 - step } else { 16 + step };
            let [middle, edge] = &mut self.data[column];
            let amount = |scale: f32| {
                let d = (peak * ((hype + scale) / (scale + 1.)) - slew).abs();
                gap.abs() / (gap.abs() + 7. * d).max(f32::MIN_POSITIVE)
            };
            let strength = 11. * rms * amount(6.);
            // Deliberately asymmetric in Chris's meter. The right-hand
            // "vibe" numerator uses raw slew where the left uses peak.
            let source = if i == 0 { f.peak[0] } else { f.slew[1] };
            let vibe = (((source * 8.5).min(6.18) * amount(4.)).powf(1.618) * 0.13).sin() * PI;
            let size = (vibe * (1. - hype) + strength * hype) * (1. + (hype * PI).sin() * 0.25);
            if size > 1. {
                middle[2] = middle[2].max(1.618);
                edge[2] = edge[2].max(size - 1.);
            } else if slew > peak {
                middle[1] = middle[1].max(((180. + slew - peak) / 256.).min(1.));
                edge[1] = edge[1].max(((180. - gap + slew - peak) / 256.).min(1.));
            } else {
                middle[0] = middle[0].max((255. - peak + slew) / 256.);
                edge[0] = edge[0].max((gap - peak + slew) / 256.);
            }
        }
    }

    pub(super) fn colors(&self) -> [[u32; 2]; 33] {
        self.data
            .map(|pair| pair.map(|row| emission(row, self.dark.get())))
    }

    pub(super) fn draw(&self, c: &mut Canvas<'_>, area: Rect) {
        // Appearance changes already trigger a repaint. Compare subsequent
        // readings in the palette that is actually on screen.
        self.dark.set(c.colors.dark);
        c.rect(
            area,
            if c.colors.dark {
                0x060809
            } else {
                c.colors.line
            },
        );
        let w = area.w / 33.;
        let h = area.h / 4.;
        for (i, [middle, edge]) in self.colors().into_iter().enumerate() {
            for (j, row) in [edge, middle, middle, edge].into_iter().enumerate() {
                c.rect(
                    Rect::new(area.x + w * i as f32, area.y + h * j as f32, w - 0.8, h),
                    row,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dim_cells_keep_decaying_between_visible_steps_in_both_themes() {
        use airwindows_panel::Feed;
        let feed = std::sync::Arc::new(Feed::default());
        let mut reader = Feed::subscribe(Some(&feed));
        for dark in [false, true] {
            let mut strip = Strip::default();
            strip.dark.set(dark);
            strip.push(Reading::default());
            // Blue decays by 2% per reading. Starting at 3 / 255 the
            // first step rounds to the same color, but the tenth crosses 2.5.
            strip.data[0][0][2] = 3. / 255.;
            let mut meter = crate::meter::Meter::Strip(Box::new(strip));
            for i in 1..=10 {
                feed.publish(Reading::default());
                let (_, changed) = meter.drain(&mut reader).unwrap();
                assert_eq!(changed, i == 10, "dark={dark} step={i}");
            }
        }
    }

    #[test]
    fn independently_places_left_and_right_and_retains_the_two_decay_rates() {
        let mut strip = Strip::default();
        strip.push(Reading {
            peak: [0.5, 1.],
            slew: [0., 1.],
            zero: [100., 100.],
            ..Reading::default()
        });
        let red = strip.data[8][0][0];
        let green = strip.data[32][0][1];
        assert_eq!(red, 155. / 256.);
        assert_eq!(green, 1.);
        let edge = strip.data[32][1][1];
        strip.push(Reading::default());
        assert_eq!(strip.data[8][0][0], red * 0.92);
        assert_eq!(strip.data[32][1][1], edge * 0.91);
    }
}
