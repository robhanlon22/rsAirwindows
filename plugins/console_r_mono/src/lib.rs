//! ConsoleRMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel, Precision,
    console::r::{Block, Processor},
    noise,
};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Serial<State, 17, 48000>, 17, 0b1>,
    metadata::METADATA
);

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
        let block = Block::new(sample_rate, controls, [f64::from(*fader).powf(2.0)]);
        for sample in samples {
            let x = noise::high_gain_denormal(*sample, self.seed);
            let [mut output] = self.strip.process([x], &block);
            // The mono processor dithers at both host precisions.
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 3.553e-44);
            *sample = output;
        }
    }
}
