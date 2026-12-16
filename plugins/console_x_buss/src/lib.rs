//! ConsoleXBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    console::{buss, curve, x},
    noise, ramp,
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
    cuts: buss::Cuts,
    mixer: x::Mixer,
    noise: noise::Stereo,
}

impl Kernel<37> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 37],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.cuts.tune_x(params[0], params[1], sample_rate);
        let block = self.mixer.prepare(sample_rate, params);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self
                .cuts
                .process_x(buss::Stage::Input, self.noise.input(*l, *r), ramp);
            let decoded = input.map(|x| curve::power_decode(x) * 1.618033988749895);
            let mixed = self.mixer.process_buss(decoded, ramp, &block, |bands| {
                self.cuts.process_x(buss::Stage::Middle, bands, ramp)
            });
            let filtered = self.cuts.process_x(buss::Stage::Output, mixed, ramp);
            [*l, *r] = self.noise.dither_both(filtered, precision);
        }
    }
}
