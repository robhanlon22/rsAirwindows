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

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Serial<State, 18, 48000>, 18, 0b1>,
    metadata::METADATA; editor = airwindows_editor::EDITOR
);

#[derive(Debug, Default)]
struct State {
    strip: Processor<2>,
    noise: noise::Stereo,
}

impl Kernel<18> for State {
    const GROUP_TICKS: bool = true;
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
        let block = Block::new(sample_rate, controls, gains);
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.noise.high_gain_input(*l, *r);
            let output = self.strip.process(frame, &block);
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
