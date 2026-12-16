//! SingleEndedTriode · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, math, noise};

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
struct State(noise::Stereo);

fn triode(sample: f64, drive: f64) -> f64 {
    if drive == 0.0 {
        return sample;
    }
    let gain = drive + 0.001;
    // Undo the DC offset after applying the biased transfer curve.
    (clip::sine(sample * gain - 0.5) + 0.5f64.sin()) / gain
}

fn crossover(sample: f64, soft: f64, hard: f64) -> f64 {
    // Apply the two polarities separately. A soft crossing that lands
    // exactly on zero enters the negative branch of the hard stage.
    let signed = |sample: f64, magnitude: f64| {
        let level = magnitude.max(0.0);
        if sample > 0.0 { level } else { -level }
    };
    let mut x = sample;
    if soft > 0.0 {
        let magnitude = x.abs();
        x = signed(x, magnitude - soft * (magnitude + magnitude.sqrt()));
    }
    if hard > 0.0 {
        x = signed(x, x.abs() - hard);
    }
    x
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
        let [drive, ab, b, wet] = params.map(f64::from);
        let drive = drive.powf(2.0) * 8.0;
        let soft = ab.powf(3.0) / 8.0;
        let hard = b.powf(7.0) / 8.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.0.input(*l, *r);
            let shaped = dry.map(|x| crossover(triode(x, drive), soft, hard));
            [*l, *r] = self.0.output(math::mix(dry, shaped, wet), precision);
        }
    }
}
