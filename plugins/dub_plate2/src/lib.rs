//! DubPlate2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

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

use airwindows_dsp::{
    filters::baxandall::{Shelves, Tone},
    groove::{Cutter, Settings},
};
use std::f64::consts::FRAC_PI_2;

#[derive(Default)]
struct State {
    tone: Tone,
    cutter: Cutter,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, treble, bass] = params.map(f64::from);
        let gain = (input * 2.0).powf(2.0);
        let tone = Shelves::quadratic(rate, treble, bass);
        let scale = math::scale(rate);
        let settings = Settings {
            side: 0.01862 / scale,
            mid: 0.01102 / scale,
            slew: [0.1442 / scale, 0.0274 / scale],
            blend: [0.5; 2],
        };
        for (l, r) in left.iter_mut().zip(right) {
            let encoded = self
                .noise
                .input(*l, *r)
                .map(|x| (x * gain).clamp(-FRAC_PI_2, FRAC_PI_2).sin());
            let decoded = self
                .tone
                .process(encoded, &tone)
                .map(|x| x.clamp(-0.99999, 0.99999).asin());
            let frame = self.cutter.process(decoded, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
