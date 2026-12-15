//! ConsoleR · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::r::{Block, Processor};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleR",
    "rscnrl",
    &[
        Parameter::new("Cha/Bus", 0.0),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Hipass", 0.0),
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
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    strip: Processor<2>,
    noise: noise::Stereo,
}

impl Kernel<18> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 18],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [controls @ .., pan, fader] = params;
        let gains = console::purest::pan(f64::from(*fader).powf(2.0), *pan);
        let peak = left
            .iter()
            .chain(right.iter())
            .fold(0.0_f64, |peak, x| peak.max(x.abs()));
        let block = Block::new(sample_rate, controls, gains, peak);
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.noise.input(*l, *r);
            let output = self.strip.process(frame, &block);
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
