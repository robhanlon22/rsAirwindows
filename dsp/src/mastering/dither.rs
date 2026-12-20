//! Dark and Ten Nines share slope history. Only Ten Nines uses the alternating error.
//! All except floating-point bypass quantize to signed 24-bit steps.

use crate::{
    Precision, noise,
    quantize::{Benford, Dark, SlopeWindow, TenNines},
};

const SCALE: f64 = 8_388_608.0;

#[derive(Debug, Clone, Copy)]
pub(super) enum Mode {
    Dark(SlopeWindow),
    TenNines(SlopeWindow),
    Triangular,
    Paul,
    Njad,
    Bypass(Precision),
}

impl Mode {
    pub(super) fn new(index: usize, depth: SlopeWindow, precision: Precision) -> Self {
        [
            Self::Dark(depth),
            Self::TenNines(depth),
            Self::Triangular,
            Self::Paul,
            Self::Njad,
            Self::Bypass(precision),
        ][index]
    }
}

#[derive(Debug, Default)]
pub(super) struct Dither {
    dark: Dark,
    slope_active: bool,
    quiet: crate::stages::SilentFrames,
    ten_nines: TenNines,
    previous_draw: crate::dither::DrawHistory<f64, 8>,
    benford: Benford,
}

impl Dither {
    pub(super) fn begin(&mut self, mode: Mode, rate: f64) {
        self.previous_draw.prepare(rate);
        self.benford.prepare(rate);
        let slope = matches!(mode, Mode::Dark(_) | Mode::TenNines(_));
        if self.slope_active && !slope {
            self.dark.clear();
        }
        self.slope_active = slope;
        if !matches!(mode, Mode::Dark(_)) {
            self.quiet = Default::default();
        }
        if !matches!(mode, Mode::Njad) {
            self.benford.clear_error();
        }
        // A return from another dither or bypass must not play a
        // correction from the last time Ten Nines was selected.
        if !matches!(mode, Mode::TenNines(_)) {
            self.ten_nines = TenNines::default();
        }
    }

    pub(super) fn mono(&mut self, sample: f64, mode: Mode, seed: &mut u32) -> f64 {
        match mode {
            Mode::Dark(depth) => {
                let idle = self
                    .quiet
                    .advance_at(crate::quantize::below_half_step(sample, SCALE), depth.hold);
                if idle != 0 {
                    if idle == 1 {
                        self.dark.clear();
                    }
                    return 0.;
                }
                self.dark.quantize(sample * SCALE, depth) / SCALE
            }
            Mode::TenNines(depth) => {
                self.ten_nines
                    .quantize(&mut self.dark, sample * SCALE, depth)
                    / SCALE
            }
            Mode::Triangular => quantize_with_noise(sample, triangular(seed)),
            Mode::Paul => {
                let offset = self.paul(*seed, false);
                // The mono path has no stereo redraw to advance this generator.
                noise::xorshift(seed);
                quantize_with_noise(sample, offset)
            }
            Mode::Njad => {
                (self.benford.quantize(noise::flush_tiny(sample) * SCALE) / SCALE).clamp(-1.0, 1.0)
            }
            Mode::Bypass(precision) => {
                noise::xorshift(seed);
                noise::dither_at_precision(sample, *seed, precision)
            }
        }
    }

    pub(super) fn stereo(
        [left, right]: [&mut Self; 2],
        [l, r]: [f64; 2],
        mode: Mode,
        noise: &mut noise::Stereo,
    ) -> [f64; 2] {
        // Only the two wide modes compare draws across channels.
        if !matches!(mode, Mode::Triangular | Mode::Paul) {
            return [
                left.mono(l, mode, &mut noise.left),
                right.mono(r, mode, &mut noise.right),
            ];
        }

        let mut states = [left, right];
        let mut seeds = [&mut noise.left, &mut noise.right];
        let mut draw = |i: usize, retry: bool| {
            let seed = &mut *seeds[i];
            if matches!(mode, Mode::Triangular) {
                triangular(seed)
            } else {
                if retry {
                    noise::xorshift(seed);
                }
                states[i].paul(*seed, retry)
            }
        };

        // Preserve the original L/R/L retry order and the final seed on each channel.
        let mut offsets = [draw(0, false), draw(1, false)];
        for i in [0, 1, 0] {
            if (offsets[0] - offsets[1]).abs() >= 0.5 {
                break;
            }
            offsets[i] = draw(i, true);
        }
        [
            quantize_with_noise(l, offsets[0]),
            quantize_with_noise(r, offsets[1]),
        ]
    }

    fn paul(&mut self, seed: u32, retry: bool) -> f64 {
        let current = f64::from(seed) / noise::UINT_MAX;
        if retry {
            current - self.previous_draw.replace_current(current)
        } else {
            self.previous_draw.push(current);
            current - self.previous_draw.at(1)
        }
    }
}

fn triangular(seed: &mut u32) -> f64 {
    let first = f64::from(*seed) / noise::UINT_MAX;
    noise::xorshift(seed);
    -1.0 + first + f64::from(*seed) / noise::UINT_MAX
}

fn quantize_with_noise(sample: f64, offset: f64) -> f64 {
    (sample * SCALE + offset).floor() / SCALE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returning_to_a_shaper_does_not_replay_an_old_correction() {
        let mut d = Dither::default();
        let mut seed = 123456789;
        let ten = Mode::TenNines(crate::quantize::depth(44100.));
        d.begin(ten, 44100.);
        for i in 0..4096 {
            d.mono([1., 0.5, -0.5, -1., -0.5, 0.5][i % 6] / 32., ten, &mut seed);
        }
        d.begin(Mode::Bypass(Precision::Double), 44100.);
        d.begin(ten, 44100.);
        assert_eq!(d.mono(0., ten, &mut seed), 0.);
        d.begin(Mode::Dark(crate::quantize::depth(44100.)), 44100.);
        d.mono(
            -0.125,
            Mode::Dark(crate::quantize::depth(44100.)),
            &mut seed,
        );
        for i in 0..4096 {
            let y = d.mono(0., Mode::Dark(crate::quantize::depth(44100.)), &mut seed);
            if i >= 2048 {
                assert_eq!(y, 0.);
            }
        }
    }

    #[test]
    fn wide_dither_retries_left_right_left_for_close_draws() {
        // Seed 1 starts with two very small draws, forcing all three retries.
        let mut first = 1;
        noise::xorshift(&mut first);
        let mut second = first;
        noise::xorshift(&mut second);
        let mut third = second;
        noise::xorshift(&mut third);

        // Triangular consumes one extra draw per channel before the retries.
        for (mode, expected) in [
            (Mode::Paul, (second, first)),
            (Mode::Triangular, (third, second)),
        ] {
            let [mut left, mut right] = [Dither::default(), Dither::default()];
            let mut noise = noise::Stereo { left: 1, right: 1 };
            Dither::stereo([&mut left, &mut right], [0.0; 2], mode, &mut noise);
            assert_eq!((noise.left, noise.right), expected, "{mode:?}");
        }
    }
}
