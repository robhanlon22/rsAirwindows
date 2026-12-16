//! DeRez · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    de_rez::{Reducer, Settings},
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

#[derive(Debug, Default)]
struct State {
    reducer: Reducer,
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
        let [rate, resolution] = *params;
        let settings = Settings::new(rate, resolution, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            // The smoothed step can still quantize after Rez returns to full.
            let input = [*l, *r];
            let held = self.reducer.sample_and_hold(input, &settings);
            [*l, *r] = self.noise.output(self.reducer.quantize(held), precision);
        }
    }
}
