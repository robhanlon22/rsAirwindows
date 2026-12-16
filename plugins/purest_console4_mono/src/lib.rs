//! PurestConsole4Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, MonoKernel, Precision};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

use airwindows_dsp::{console::purest, noise};

#[derive(Default)]
struct State {
    strip: purest::Strip,
    noise: noise::Stereo,
}

impl MonoKernel<3> for State {
    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 3],
        samples: &mut [f64],
    ) {
        let &[mode, smooth, gain] = params;
        let timing = purest::timing(rate, smooth);
        let seed = &mut self.noise.left;
        for sample in samples {
            let input = noise::denormal(*sample, *seed);
            *sample = self
                .strip
                .process(input, f64::from(mode), &timing, f64::from(gain));
            // The mono AU dithers both host paths.
            noise::xorshift(seed);
            noise::dither(sample, *seed, 3.553e-44);
        }
    }
}
