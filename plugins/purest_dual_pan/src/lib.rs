//! PurestDualPan · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, ramp};

airwindows_dsp::plugin!(stereo, ramp::Continuous<State, 4>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

fn pan(sample: f64, volume: f64, position: f64) -> [f64; 2] {
    let angle = position * 1.57079633;
    let level = volume * 2.0;
    let gain = level.powf(level + 0.6180339887498949);
    [
        (1.57079633 - angle).sin() * gain * sample,
        angle.sin() * gain * sample,
    ]
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [vol_l, pan_l, vol_r, pan_r] = params.map(f64::from);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.high_gain_input(*l, *r);
            let left = pan(a, vol_l, pan_l);
            let right = pan(b, vol_r, pan_r);
            let output = std::array::from_fn(|ch| left[ch] + right[ch]);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
