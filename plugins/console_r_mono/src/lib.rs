//! ConsoleRMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, MonoKernel, Precision,
    console::r::{Block, Processor},
    noise,
};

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

#[derive(Debug)]
struct State {
    strip: Processor<1>,
    seed: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            strip: Processor::default(),
            seed: 123_456_789,
        }
    }
}

impl MonoKernel<17> for State {
    fn render_mono(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 17],
        samples: &mut [f64],
    ) {
        let [controls @ .., fader] = params;
        let peak = samples.iter().fold(0.0_f64, |peak, x| peak.max(x.abs()));
        let block = Block::new(sample_rate, controls, [f64::from(*fader).powf(2.0)], peak);
        for sample in samples {
            let x = noise::denormal(*sample, self.seed);
            let [mut output] = self.strip.process([x], &block);
            // The mono processor dithers at both host precisions.
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 3.553e-44);
            *sample = output;
        }
    }
}
