//! ConsoleX3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, MonoKernel, Precision, console::x3::Strip, noise};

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

struct State {
    strip: Strip<1>,
    seed: u32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            strip: Default::default(),
            seed: 123456789,
        }
    }
}
impl MonoKernel<21> for State {
    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 21],
        samples: &mut [f64],
    ) {
        let [controls @ .., fader] = *params;
        let settings = Strip::<1>::settings(rate, &controls, [f64::from(fader).powf(2.0); 2]);
        for x in samples {
            let input = noise::denormal(*x, self.seed);
            [*x] = self.strip.process([input], &settings);
            // The mono processor adds its tiny dither in both host formats.
            noise::xorshift(&mut self.seed);
            noise::dither(x, self.seed, 3.553e-44);
        }
    }
}
