//! ConsoleX2Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    console::{buss, curve, x2},
    math, noise, ramp,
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

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    eq: x2::Equalizer,
    compressor: buss::Compressor,
    output: buss::Output,
}

impl Kernel<11> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 11],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [eq @ .., threshold, pan, fader] = params.map(f64::from);
        self.eq.prepare(eq, sample_rate, left.len());
        let scale = math::scale(sample_rate);
        self.compressor.prepare(threshold, scale);
        self.output.prepare(pan, fader, scale);

        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let decoded = input.map(curve::power_decode);
            let equalized = self.eq.process(decoded);
            let compressed = self.compressor.process(equalized);
            let output = self.output.process(compressed, ramp);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
