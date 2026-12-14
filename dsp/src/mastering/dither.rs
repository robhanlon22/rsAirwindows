//! The Mastering output modes share dither histories across parameter changes.
//! All except floating-point bypass quantize to signed 24-bit steps.

use crate::{
    noise,
    quantize::{Benford, Dark, TenNines},
    Precision,
};

const SCALE: f64 = 8_388_608.0;

#[derive(Debug, Clone, Copy)]
pub(super) enum Mode {
    Dark(usize),
    TenNines(usize),
    Triangular,
    Paul,
    Njad,
    Bypass(Precision),
}

impl Mode {
    pub(super) fn new(index: usize, scale: f64, precision: Precision) -> Self {
        let depth = ((17.0 * scale) as usize).clamp(3, 98);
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
    ten_nines: TenNines,
    previous_draw: f64,
    benford: Benford,
}

impl Dither {
    pub(super) fn mono(&mut self, sample: f64, mode: Mode, seed: &mut u32) -> f64 {
        match mode {
            Mode::Dark(depth) => self.dark.quantize(sample * SCALE, depth) / SCALE,
            Mode::TenNines(depth) => {
                let shaped = sample * SCALE + self.ten_nines.correction();
                let quantized = self.dark.quantize(shaped, depth);
                self.ten_nines.feed_back(shaped, quantized);
                quantized / SCALE
            }
            Mode::Triangular => quantize_with_noise(sample, triangular(seed)),
            Mode::Paul => {
                let offset = self.paul(*seed);
                // The mono path has no stereo redraw to advance this generator.
                noise::xorshift(seed);
                quantize_with_noise(sample, offset)
            }
            Mode::Njad => (self.benford.quantize(sample * SCALE) / SCALE).clamp(-1.0, 1.0),
            Mode::Bypass(precision) => float_dither(sample, seed, precision),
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
                states[i].paul(*seed)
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

    fn paul(&mut self, seed: u32) -> f64 {
        let current = f64::from(seed) / noise::UINT_MAX;
        current - std::mem::replace(&mut self.previous_draw, current)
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

fn float_dither(sample: f64, seed: &mut u32, precision: Precision) -> f64 {
    let (rounded, weight) = if precision.is_single() {
        (f64::from(sample as f32), 5.5e-36)
    } else {
        (sample, 1.1e-44)
    };
    let exponent = noise::exponent(rounded);
    noise::xorshift(seed);
    sample
        + (f64::from(*seed) - f64::from(i32::MAX)) * weight * 2.0_f64.powf(f64::from(exponent + 62))
}

#[cfg(test)]
mod tests {
    use super::*;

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
