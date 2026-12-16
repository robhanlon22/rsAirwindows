//! MidBump · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    mid_bump::{self, Equalizer},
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
    noise: noise::Stereo,
    channels: [Equalizer; 2],
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = (1.0 / 48000.0) * rate;
        let tuning = mid_bump::tune(scale, params.map(f64::from));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| self.channels[i].process(input[i], &tuning));
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
