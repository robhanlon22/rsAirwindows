//! ConsoleX3. Three overlapping point fields and the colour of the
//! accumulated fourteen-bin scores. All three keep running at every blend.
use super::{Canvas, Reading, Rect, clip, ink, rgb, zero};
use std::f32::consts::{GOLDEN_RATIO, PI};

const BINS: usize = 14;

#[derive(Debug)]
pub(crate) struct Tone {
    bins: [[f32; BINS]; 3],
    scores: [f32; 3],
    tint: [f32; 3],
    stop: f32,
    clip: f32,
}

impl Default for Tone {
    fn default() -> Self {
        Self {
            bins: [[0.; BINS]; 3],
            scores: [10.; 3],
            tint: [1.; 3],
            stop: 0.,
            clip: 180.,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Dot {
    peak: f32,
    slew: f32,
    bass: f32,
    sizes: [f32; 3],
    ink: u32,
    clip: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Column([Dot; 2]);

fn weights(blend: f32) -> [f32; 3] {
    let angle = blend.clamp(0., 1.) * 2.;
    [
        (1. - angle).max(0.),
        1. - (angle - 1.).abs(),
        (angle - 1.).max(0.),
    ]
    .map(f32::sqrt)
}

impl Column {
    pub(super) fn draw(self, c: &mut Canvas<'_>, area: Rect, blend: f32) {
        let scale = area.h / 200.;
        let [peak, slew, bass] = weights(blend);
        for dot in self.0 {
            if let Some(y) = dot.clip {
                c.rect(
                    Rect::new(
                        area.x,
                        area.y + scale * y,
                        1.9 * area.w,
                        (201.9 - y) * scale,
                    ),
                    clip(c.colors.dark),
                );
            }
            if dot.peak <= 1. {
                continue;
            }
            let color = ink(dot.ink, c.colors.dark);
            let mut paint = |y: f32, width, height: f32, opacity| {
                c.tint(
                    Rect::new(area.x, area.y + y * scale, width * area.w, height * scale),
                    color,
                    opacity,
                );
            };
            let [p, s, b] = dot.sizes;
            paint(200. - dot.peak, p + 0.618, p + 0.618, peak);
            if dot.slew > 194. {
                let high = dot.slew - 194.;
                paint(200. - high.sqrt() * 1.618, 1.618, high.min(196.), slew);
            } else {
                paint(200. - dot.slew, s + 0.618, s, slew);
            }
            let radius = b + (dot.peak / 140.).powi(4).min(area.h * 50.);
            paint(dot.bass, radius, radius, bass);
        }
    }
}

impl Tone {
    fn dot(&mut self, f: Reading, i: usize) -> Dot {
        let peak = f.peak[i] * 200.;
        let slew = f.slew[i].sqrt() * 300.;
        let gap = zero(f.zero[i]).max(0.);
        let bass = (gap.sqrt() * 16.2 - 20.).min(199.);
        let clip = if peak > 196. {
            let y = self.clip;
            self.clip *= 0.99;
            if f.peak[1 - i] * 200. > 197. {
                self.clip *= 0.975;
            }
            Some(y)
        } else {
            self.clip = 180.;
            None
        };
        if peak <= 1. {
            return Dot::default();
        }
        let difference = slew - peak * 0.945_433_44;
        let p = f.peak[i] * 64. / (difference.abs() + 6.180_34);
        let s = (0.1618 / p).sin() * 6.18 + slew.sqrt() * 0.1618;
        let b = (gap * 0.1 * f.peak[i]).sqrt();
        let ink = if p > 1. {
            rgb([
                0.31 + difference.max(0.) * 0.029,
                0.58 + (-difference).max(0.) * 0.012,
                1.,
            ])
        } else if slew > peak {
            rgb([0.79 + slew / 380., 0.38, 0.24])
        } else {
            rgb([0.22, 0.67 + 0.33 * ((160. - peak) / 160.).max(0.), 0.46])
        };
        Dot {
            peak,
            slew,
            bass,
            sizes: [p, s, b],
            ink,
            clip,
        }
    }

    fn update_tint(&mut self, power: f32) {
        let [r, g, b] = self.scores;
        let max = (r + 1e-8).max(g).max(b);
        let floor = r.min(g).min(b) / max;
        self.stop = floor.powi(3);
        let [r, g, b] = self.scores.map(|x| (x / max).powf(GOLDEN_RATIO));
        // Cyan is perceptually close to white. Preserve the upstream
        // correction instead of substituting a generic hue map.
        let cyan = ((1. - r).powi(2) * (1. - (g - b).powi(2))).powf(GOLDEN_RATIO);
        self.tint = [r, g - cyan, b - cyan].map(|x| x.clamp(0., 1.));
        let decay = (1. - (1. - floor) * 0.125 * power).clamp(0., 1.);
        self.scores = self.scores.map(|x| x * decay);
    }

    pub(super) fn push(&mut self, f: Reading) -> Column {
        let power = f.peak.into_iter().chain(f.slew).fold(0., f32::max);
        self.update_tint(power);
        let dots = [self.dot(f, 0), self.dot(f, 1)];
        for dot in dots {
            let peak = dot.peak - (180. - self.clip) * GOLDEN_RATIO;
            for (slot, value, size) in [
                (0, dot.slew, dot.sizes[1]),
                (1, dot.bass, dot.sizes[2]),
                (2, peak, dot.sizes[0]),
            ] {
                let bin = (value * (0.005 * BINS as f32)) as usize;
                // Reflect overs up to twice the range. End bins do not
                // contribute to the weighted sum.
                let index = BINS.saturating_sub(bin.abs_diff(BINS));
                if (1..BINS).contains(&index) {
                    self.bins[slot][index] += size;
                }
            }
        }
        for (i, bins) in self.bins.iter_mut().enumerate() {
            for (n, bin) in bins.iter_mut().enumerate() {
                *bin = (*bin - GOLDEN_RATIO * 0.1).clamp(0., GOLDEN_RATIO);
                let scale = if i == 1 { PI } else { PI / 2. };
                self.scores[i] += bin.sin() * (n as f32 / BINS as f32 * scale).sin();
            }
        }
        Column(dots)
    }

    // A single-color score adds that hue to graphite or absorbs the other
    // channels from white. Neutral scores leave either paper unchanged.
    fn background(&self, y: f32, dark: bool) -> u32 {
        let stop = self.stop;
        let amount = if y < stop {
            y / stop * (1. - stop)
        } else if stop < 1. {
            1. - (1. - y) / (1. - stop) * stop
        } else {
            0.
        };
        if dark {
            let neutral = self.tint.into_iter().fold(1., f32::min);
            let [r, g, b] = self.tint.map(|v| (v - neutral) * amount * 0.14);
            rgb([0.031 + r, 0.043 + g, 0.051 + b])
        } else {
            let brightest = self.tint.into_iter().fold(0., f32::max);
            rgb(self.tint.map(|v| 1. - (brightest - v) * amount * 0.105))
        }
    }

    pub(super) fn backdrop(&self, c: &mut Canvas<'_>, area: Rect) {
        let steps = area.h.ceil() as usize;
        for row in 0..steps {
            let y = row as f32 / area.h;
            c.rect(
                Rect::new(area.x, area.y + row as f32, area.w, 1.),
                self.background(y, c.colors.dark),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_display_dial_blends_adjacent_fields_at_constant_power() {
        for (value, field) in [(0., [1., 0., 0.]), (0.5, [0., 1., 0.]), (1., [0., 0., 1.])] {
            assert_eq!(weights(value), field);
        }
        let [p, s, b] = weights(0.25);
        assert_eq!(p, s);
        assert_eq!(b, 0.);
        assert!((p * p + s * s - 1.).abs() < 1e-6);
    }

    #[test]
    fn repeated_stereo_clips_grow_and_a_quiet_column_resets_the_height() {
        let mut tone = Tone::default();
        let f = Reading {
            peak: [1.; 2],
            ..Reading::default()
        };
        let first = tone.push(f);
        assert_eq!(first.0[0].clip, Some(180.));
        assert!(tone.push(f).0[0].clip < first.0[1].clip);
        tone.push(Reading::default());
        assert_eq!(tone.push(f).0[0].clip, Some(180.));
    }

    #[test]
    fn both_papers_limit_the_tint_at_every_score_extreme() {
        for tint in [
            [1.; 3],
            [1., 0., 1.],
            [1., 0., 0.],
            [0., 1., 1.],
            [0., 0., 1.],
        ] {
            for stop in [0., 0.1, 0.5, 0.9, 1.] {
                let tone = Tone {
                    tint,
                    stop,
                    ..Tone::default()
                };
                for row in 0..=200 {
                    let y = row as f32 / 200.;
                    let bytes = tone.background(y, true).to_be_bytes();
                    let light = tone.background(y, false).to_be_bytes();
                    assert!(bytes[1..].iter().all(|&v| v <= 49));
                    assert!(light[1..].iter().all(|&v| v >= 228));
                    if tint == [1.; 3] {
                        assert_eq!(bytes, [0, 8, 11, 13]);
                        assert_eq!(light, [0, 255, 255, 255]);
                    }
                }
            }
        }
    }

    #[test]
    fn repeated_tone_tints_the_next_increment_and_reset_is_neutral() {
        let mut tone = Tone::default();
        let frame = Reading {
            peak: [0.5; 2],
            slew: [0.1; 2],
            zero: [64.; 2],
            ..Reading::default()
        };
        tone.push(frame);
        assert_eq!(tone.tint, [1.; 3]);
        tone.push(frame);
        assert_ne!(tone.tint, [1.; 3]);
        assert!(tone.tint.iter().all(|x| x.is_finite()));
    }
}
