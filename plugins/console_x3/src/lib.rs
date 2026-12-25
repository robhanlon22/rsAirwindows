//! ConsoleX3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{self, x3::Strip},
    noise,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Serial<State, 22, 96000>,
        22,
        0b10100011100011110000,
    >,
    metadata::METADATA; editor = airwindows_editor::EDITOR
);

#[derive(Default)]
struct State {
    strip: Strip<2>,
    noise: noise::Stereo,
}
impl Kernel<22> for State {
    const GROUP_TICKS: bool = true;

    fn reset(&mut self) {
        self.strip.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 22],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [controls @ .., pan, fader] = *params;
        let output = console::purest::pan(f64::from(fader).powf(2.0), pan);
        let settings = self.strip.prepare(rate, &controls, output, [left, right]);
        let mut start = 0;
        while start + 2 <= left.len() {
            let mut preview = self.noise.clone();
            let input: [_; 2] = std::array::from_fn(|i| {
                let frame = preview.high_gain_input(left[start + i], right[start + i]);
                preview.advance_decorrelated();
                frame
            });
            for frame in self.strip.group(input, &settings) {
                [left[start], right[start]] = self.noise.output_decorrelated(frame, precision);
                start += 1;
            }
        }
        for (l, r) in left[start..].iter_mut().zip(&mut right[start..]) {
            let input = self.noise.high_gain_input(*l, *r);
            let frame = self.strip.process(input, &settings);
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
