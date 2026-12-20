//! Zoom · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    depth: airwindows_dsp::stages::Selection<5>,
    amount: airwindows_dsp::ramp::Level,
    noise: noise::Stereo,
}

fn zoom_stage(x: f64, amount: f64) -> f64 {
    const SCALE: f64 = 1.57079633;
    if amount > 0.0 {
        x * (1.0 - amount) + clip::sine(x * SCALE) * amount
    } else if amount < 0.0 && x != 0.0 {
        let phase = x.abs() * SCALE;
        let farther = if phase > SCALE {
            1.0
        } else {
            1.0 - phase.cos()
        };
        x * (1.0 + amount) - farther.copysign(x) * amount * SCALE
    } else {
        x
    }
}

fn shape(mut frame: [f64; 2], mut amount: f64, order: usize) -> [f64; 2] {
    // One choice sets both the exponent on the control and the
    // number of passes over the signal. Mix complete responses.
    for _ in 0..(order as f64).sqrt().ceil() as usize {
        amount *= amount.abs();
    }
    for _ in 0..order {
        frame = frame.map(|x| zoom_stage(x, amount));
    }
    frame
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let target = f64::from(params[0]) * 2.0 - 1.0;
        let depth = airwindows_dsp::stages::ceiling_depth(target.abs() * 4. + 1.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            // The signed control is raised to the eighth power at
            // full depth. Round both ends of a polarity reversal.
            let amount = self.amount.follow(target, 2. * rate);
            let end = self.depth.fractional(depth, rate);
            let output = if self.depth.weight(end) == 1. {
                shape(input, amount, end)
            } else {
                let mut output = [0.; 2];
                for order in 1..=end {
                    let weight = self.depth.weight(order);
                    if weight > 0. {
                        let tap = shape(input, amount, order);
                        output[0] += tap[0] * weight;
                        output[1] += tap[1] * weight;
                    }
                }
                output
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
