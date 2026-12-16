//! Baxandall · Airwindows (MIT)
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
        let [treble, bass, output] = params.map(f64::from);
        let settings = Shelves::decibels(sample_rate, treble, bass, 30.0);
        let gain = 10.0f64.powf((output * 30.0 - 15.0) / 20.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r).map(|x| (x * gain).sin());
            let frame = self
                .tone
                .process(input, &settings)
                .map(|x| x.clamp(-1.0, 1.0).asin());
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
