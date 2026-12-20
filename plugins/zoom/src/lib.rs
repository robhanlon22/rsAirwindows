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
    depth: airwindows_dsp::ramp::Crossfade<usize>,
    amount: airwindows_dsp::ramp::Control,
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
        let stages = (target.abs() * 4.0 + 1.0).ceil() as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let amount = self.amount.at_rate(target, rate);
            let output = self.depth.render(stages, rate, |count| {
                // The same discrete choice sets both the exponent on
                // the control and the number of passes over the signal.
                let mut zoom = amount;
                for _ in 0..(count as f64).sqrt().ceil() as usize {
                    zoom *= zoom.abs();
                }
                let mut frame = input;
                for _ in 0..count {
                    frame = frame.map(|x| zoom_stage(x, zoom));
                }
                frame
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
