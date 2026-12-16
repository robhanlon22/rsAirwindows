//! SlewSonic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    filters::{
        Lowpass,
        sections::{Slew, Tuning},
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
    filter: Slew,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [mute, bright] = params.map(f64::from);
        let frequency = ((mute * 20000.0 + 5000.0) / sample_rate).min(0.499);
        let tuning = Tuning::new::<Lowpass>(frequency, [2.2469796, 0.80193774, 0.55495813, 0.5]);
        let levels = math::stage_mix(bright);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.filter.process(input, &tuning, levels);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
