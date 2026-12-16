//! ZRegion2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise, ramp};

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

use airwindows_dsp::filters::{
    drive,
    regions::{Bands, RampedRegion},
    z::Output,
};

#[derive(Debug, Default)]
struct State {
    region: RampedRegion,
    output: Output,
    previous: Option<[f64; 3]>,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, first, last, poles, mix] = params.map(f64::from);
        let gain = drive::input_gain(input);
        let target = [gain, poles, mix];
        let [start_gain, start_poles, start_mix] = self.previous.replace(target).unwrap_or(target);
        let bands = Bands::new(rate, first, last, poles);
        self.region.tune(&bands);
        self.output.tune(rate);
        for (l, r, step) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            let trim = step.between(start_gain, gain);
            let depth = step.between(start_poles, poles);
            let wet = step.between(start_mix, mix);
            let bands = self
                .region
                .process(dry.map(|x| x * trim), &bands, depth, step);
            let shaped = self.output.process(bands);
            [*l, *r] = self.noise.output(math::mix(dry, shaped, wet), precision);
        }
    }
}
