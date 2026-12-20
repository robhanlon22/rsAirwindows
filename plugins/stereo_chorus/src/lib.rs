//! StereoChorus · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{
        History,
        modulation::{Emphasis, TAP_SCALE, advance_phase, integer_tap_sum},
    },
    noise, ramp, resample,
};
use std::f64::consts::PI;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// At minimum speed and maximum depth the longest swept tap is
// 2 / (60 * 0.32^10) frames, plus three samples for the curvature.
type Line = History<[i32; 2], 4096>;
const START: [f64; 2] = [PI / 2.7, PI];

#[derive(Debug)]
struct State {
    line: Line,
    sweep: [f64; 2],
    emphasis: Emphasis,
    converter: resample::Parallel<[f32; 2]>,
    voices: ramp::Crossfade<f64>,
    speed: ramp::Control,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            line: Line::default(),
            sweep: START,
            emphasis: Emphasis::default(),
            converter: Default::default(),
            voices: Default::default(),
            speed: Default::default(),
            noise: Default::default(),
        }
    }
}

fn tap(line: &Line, ch: usize, offset: f64) -> f64 {
    let index = offset as usize;
    let samples = [index, index + 1, index + 2, index + 3].map(|i| line.at(i)[ch]);
    integer_tap_sum(offset.fract(), samples) as f64 / (2. * TAP_SCALE)
}

impl State {
    fn tick(&mut self, input: [f64; 2], speed: f64, depth: f64) {
        let bright = self.emphasis.process(input);
        self.line.push(bright.map(|x| (x * TAP_SCALE) as i32));
        let phase = self.sweep.map(f64::sin);
        let speed = self.speed.at_rate(speed, resample::WetClock::BASE);
        let frame = self
            .voices
            .render(depth, resample::WetClock::BASE, |amount| {
                std::array::from_fn(|ch| tap(&self.line, ch, amount + amount * phase[ch]))
            });
        for angle in &mut self.sweep {
            advance_phase(angle, speed);
        }
        self.converter.push(frame);
    }
}

impl Kernel<2> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            line: Line::default(),
            sweep: START,
            emphasis: Emphasis::default(),

            converter: airwindows_dsp::resample::Parallel::prepared(c),
            voices: Default::default(),
            speed: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.line.reset();
        self.sweep = START;
        self.emphasis = Emphasis::default();
        self.converter.reset();
        self.voices = Default::default();
        self.speed = Default::default();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The oscillators start with the first host input, after the analysis delay.
        self.converter.start_full_window(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let sample = self.noise.input(*l, *r);
            if let Some((input, [control_speed, control_depth])) =
                self.converter.capture(sample, [0.; 2], *params)
            {
                let speed = f64::powf(0.32 + f64::from(control_speed / 6.0f32), 10.0);
                let depth = f64::from(control_depth / 60.0f32) / speed;
                self.tick(input, speed, depth);
            }
            [*l, *r] = self.noise.output(self.converter.frame().0, precision);
        }
    }
}

#[test]
fn extreme_taps_do_not_wrap_the_curvature_correction() {
    let mut history = Line::default();
    for x in [i32::MAX, i32::MIN, i32::MAX, 0] {
        history.push([x, 0]);
    }
    let corrected = tap(&history, 0, 1.);
    assert_eq!(corrected, -171_798_692.0 / 16776704.0);
}
