//! Zoom · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, noise};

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
        _rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut zoom = f64::from(params[0]) * 2.0 - 1.0;
        let stages = zoom.abs() * 4.0 + 1.0;
        for _ in 0..stages.sqrt().ceil() as usize {
            zoom *= zoom.abs();
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut output = input;
            for _ in 0..stages.ceil() as usize {
                output = output.map(|x| zoom_stage(x, zoom));
            }
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
