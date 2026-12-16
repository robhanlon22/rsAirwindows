//! PurestConsole4Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::purest, noise};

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
    faders: [purest::Fader; 2],
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[smooth, pan, gain] = params;
        let timing = purest::timing(rate, smooth);
        let target = purest::pan(f64::from(gain).powf(2.0), pan);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let gain = self.faders[i].gain(&timing, target[i]);
                purest::channel(input[i] * gain)
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
