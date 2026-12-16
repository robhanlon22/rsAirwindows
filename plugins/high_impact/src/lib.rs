//! HighImpact · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, console, math, noise};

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
    previous: [f64; 2],
}

fn boost_attack(mut sample: f64, mut density: f64, amount: f64) -> f64 {
    while density > 1.0 {
        sample = clip::sine(sample * 1.57079633);
        density -= 1.0;
    }
    sample * (1.0 - amount) + clip::sine(sample * 1.57079633) * amount
}

fn add_sustain(x: f64, amount: f64) -> f64 {
    let phase = (x.abs() * 1.57079633).min(1.57079633);
    x * (1.0 - amount) + (1.0 - phase.cos()).copysign(x) * amount
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [impact, trim, wet] = params.map(f64::from);
        let density = impact * 5.0;
        let amount = density / 5.0;
        let sustain = 1.0 - 1.0 / (1.0 + density * impact);
        let threshold = 1.25 - amount;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let shaped = std::array::from_fn(|i| {
                let attack = boost_attack(input[i], density, amount);
                let body = add_sustain(attack, sustain);
                let limited = console::channel::limit(body, self.previous[i], threshold);
                self.previous[i] = limited;
                limited * trim
            });
            let output = math::mix(input, shaped, wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
