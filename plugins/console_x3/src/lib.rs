//! ConsoleX3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    console::{self, x3::Strip},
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
    strip: Strip<2>,
    noise: noise::Stereo,
}
impl Kernel<22> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 22],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [controls @ .., pan, fader] = *params;
        let output = console::purest::pan(f64::from(fader).powf(2.0), pan);
        let settings = Strip::<2>::settings(rate, &controls, output);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.strip.process(input, &settings);
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
