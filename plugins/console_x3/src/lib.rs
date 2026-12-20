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
    metadata::METADATA
);

#[derive(Default)]
struct State {
    strip: Strip<2>,
    noise: noise::Stereo,
}
impl Kernel<22> for State {
    const GROUP_TICKS: bool = true;

    fn render_ticks(
        &mut self,
        rate: f64,
        params: &[f32; 22],
        left: &mut [f64],
        right: &mut [f64],
        _changed: bool,
    ) {
        self.render(Precision::Double, rate, params, left, right);
    }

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
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let frame = self.strip.process(input, &settings);
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
