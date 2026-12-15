//! ConsoleRMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::r::{Block, Processor};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "ConsoleRMono",
    "rscnrm",
    &[
        Parameter::new("Cha/Bus", 0.0),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Highpas", 0.0),
        Parameter::new("Drive", 0.1),
        Parameter::new("Comp", 0.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("High", 0.0),
        Parameter::new("HighF", 0.5),
        Parameter::new("HighQ", 0.5),
        Parameter::new("Mid", 0.0),
        Parameter::new("MidF", 0.5),
        Parameter::new("MidQ", 0.5),
        Parameter::new("Low", 0.0),
        Parameter::new("LowF", 0.5),
        Parameter::new("LowQ", 0.5),
        Parameter::new("Fader", 1.0),
    ],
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

impl Kernel<17> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 17],
        left: &mut [f64],
        _right: &mut [f64],
    ) {
        let [controls @ .., fader] = params;
        let peak = left.iter().fold(0.0_f64, |peak, x| peak.max(x.abs()));
        let block = Block::new(sample_rate, controls, [f64::from(*fader).powf(2.0)], peak);
        for sample in left {
            let x = noise::denormal(*sample, self.seed);
            let [mut output] = self.strip.process([x], &block);
            // The mono processor dithers at both host precisions.
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 3.553e-44);
            *sample = output;
        }
    }
}
