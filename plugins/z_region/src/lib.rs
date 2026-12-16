//! ZRegion · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    filters::{
        drive,
        regions::{Bands, Region},
    },
    math, noise,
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
    region: Region,
    output: drive::OutputStage,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, first, last, poles, wet] = params.map(f64::from);
        let bands = Bands::new(sample_rate, first, last, poles);
        let gain = drive::input_gain(input);
        let output = drive::OutputTuning::new(sample_rate, (15500.0, 0.935), 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let filtered = self.region.process(dry.map(|x| x * gain), &bands);
            let output = self.output.process(filtered, &output, drive::quintic);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
