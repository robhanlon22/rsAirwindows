//! Tape · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, biquad, console::curve, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    paths: [Path; 2],
    bank: usize,
    last: [f64; 2],
}

const SOFTNESS: f64 = 0.6180339887498949;
#[derive(Default)]
struct Path {
    roller: [f64; 2],
    head: [f64; 2],
    resonance: biquad::Stereo,
    body: biquad::Stereo,
}

impl Path {
    fn tune(&mut self, scale: f64) {
        self.resonance.tune_bandpass(0.0072 / scale, 0.0009);
        self.body.tune_bandpass(0.032 / scale, 0.0007);
    }

    fn filter(&mut self, frame: [f64; 2], scale: f64) -> ([f64; 2], [f64; 2]) {
        let roll = (1.0 - SOFTNESS) / scale;
        let highs = std::array::from_fn(|i| {
            self.roller[i] = self.roller[i] * (1.0 - roll) + frame[i] * roll;
            self.head[i] += frame[i] * 0.05;
            let x = self.head[i];
            self.head[i] = (x - x * x * x * (0.12 / scale)).sin();
            frame[i] - self.roller[i]
        });
        self.head = [
            self.resonance.left(self.head[0]),
            self.resonance.right(self.head[1]),
        ]
        .map(curve::arcsine);
        let body = [
            self.body.left(frame[0].sin()),
            self.body.right(frame[1].sin()),
        ];
        (body.map(curve::arcsine), highs)
    }

    fn damp(&mut self, i: usize, amount: f64) -> f64 {
        let x = &mut self.head[i];
        if *x > amount {
            *x -= amount;
        }
        if *x < -amount {
            *x += amount;
        }
        *x
    }
}

fn saturate(x: f64, highs: f64) -> f64 {
    let phase = (highs.abs() * 1.57079633).min(1.57079633);
    let softened = x - (1.0 - phase.cos()).copysign(highs);
    curve::spiral(softened.clamp(-1.2533141373155, 1.2533141373155))
}

fn limit(mut x: f64, last: &mut f64) -> f64 {
    let mut previous = *last;
    if previous >= 0.99 {
        previous = if x < 0.99 {
            0.99 * SOFTNESS + x * (1.0 - SOFTNESS)
        } else {
            0.99
        };
    }
    if previous <= -0.99 {
        previous = if x > -0.99 {
            -0.99 * SOFTNESS + x * (1.0 - SOFTNESS)
        } else {
            -0.99
        };
    }
    if x > 0.99 {
        x = if previous < 0.99 {
            0.99 * SOFTNESS + previous * (1.0 - SOFTNESS)
        } else {
            0.99
        };
    }
    if x < -0.99 {
        x = if previous > -0.99 {
            -0.99 * SOFTNESS + previous * (1.0 - SOFTNESS)
        } else {
            -0.99
        };
    }
    *last = x;
    x.clamp(-0.99, 0.99)
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let gain = 10_f64.powf((f64::from(params[0]) - 0.5) * 24.0 / 20.0);
        let bump = f64::from(params[1]) * 0.1;
        // Cut before the head bump and the residual split. Boost only
        // the filtered signal so the extra gain stays inside saturation.
        let drive = gain.max(1.0);
        for path in &mut self.paths {
            path.tune(scale);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let dry = if gain < 1.0 {
                input.map(|x| x * gain)
            } else {
                input
            };
            let (filtered, highs) = self.paths[self.bank].filter(dry, scale);
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let residual = dry[i] - filtered[i];
                let saturated = saturate(filtered[i] * drive, highs[i]);
                let suppress = (1.0 - saturated.abs()) * 0.00013;
                let head = self.paths[0].damp(i, suppress) + self.paths[1].damp(i, suppress);
                limit(saturated + residual + head * bump, &mut self.last[i])
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
