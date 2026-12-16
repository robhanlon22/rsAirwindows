//! PurestDualPan · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise, ramp};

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

#[derive(Debug, Default)]
struct State {
    controls: ramp::Targets<4>,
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
        let controls = self.controls.update(params.map(f64::from));
        for (l, r, step) in ramp::frames(left, right) {
            let [a, b] = self.noise.input(*l, *r);
            let [vol_l, pan_l, vol_r, pan_r] = controls.at(step);
            let left = pan(a, vol_l, pan_l);
            let right = pan(b, vol_r, pan_r);
            let output = std::array::from_fn(|ch| left[ch] + right[ch]);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
