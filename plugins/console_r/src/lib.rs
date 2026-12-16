//! ConsoleR · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{
        self,
        r::{Block, Processor},
    },
    noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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
