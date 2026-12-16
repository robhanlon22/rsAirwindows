//! Baxandall3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    filters::baxandall::{Shelves, Tone},
    noise,
};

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
    tone: Tone,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        use std::f64::consts::FRAC_PI_2;
        let [input, treble, bass] = params.map(f64::from);
        let gain = (input * 2.0).powf(2.0);
        let settings = Shelves::quadratic(sample_rate, treble, bass);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self
                .noise
                .input(*l, *r)
                .map(|x| (x * gain).clamp(-FRAC_PI_2, FRAC_PI_2).sin());
            let frame = self
                .tone
                .process(input, &settings)
                .map(|x| x.clamp(-0.99999, 0.99999).asin());
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
