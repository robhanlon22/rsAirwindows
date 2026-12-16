//! StereoChorus · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    delay::{
        History,
        modulation::{Emphasis, advance_phase},
    },
    math, noise, resample,
};
use std::f64::consts::PI;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

// At minimum speed and maximum depth the longest swept tap is
// 2 / (60 * 0.32^10) frames, plus two samples for the curvature.
type Line = History<[i32; 2], 4096>;
const START: [f64; 2] = [PI / 2.7, PI];
const QUANTIZE: f64 = 8388352.;

#[derive(Debug)]
struct State {
    line: Line,
    sweep: [f64; 2],
    emphasis: Emphasis,
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            line: Line::default(),
            sweep: START,
            emphasis: Emphasis::default(),
            interpolation: Default::default(),
            noise: Default::default(),
        }
    }
}

fn tap(line: &Line, ch: usize, offset: f64) -> f64 {
    let index = offset as usize;
    let fraction = offset.fract();
    // Adjacent taps can hit opposite i32 limits. Widen before subtracting
    // and retain the integer truncation of each weighted sample.
    let [a, b, c] = [index, index + 1, index + 2].map(|i| i64::from(line.at(i)[ch]));
    let weighted = (a as f64 * (1. - fraction)) as i64 + b + (c as f64 * fraction) as i64;
    let correction = ((a - b) - (b - c)) / 50;
    (weighted - correction) as f64 / (2. * QUANTIZE)
}

impl State {
    fn tick(&mut self, input: [f64; 2], speed: f64, depth: f64) {
        let bright = self.emphasis.process(input);
        self.line.push(bright.map(|x| (x * QUANTIZE) as i32));
        let frame = std::array::from_fn(|ch| {
            let offset = depth + depth * self.sweep[ch].sin();
            advance_phase(&mut self.sweep[ch], speed);
            tap(&self.line, ch, offset)
        });
        self.interpolation.push(frame);
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.line.reset();
        self.sweep = START;
        self.emphasis = Emphasis::default();
        self.interpolation = Default::default();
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
        let &[control_speed, control_depth] = params;
        let overallscale = math::scale(sample_rate);
        self.interpolation.configure(overallscale);
        let speed = f64::powf(0.32 + f64::from(control_speed / 6.0f32), 10.0);
        let depth: f64 = f64::from(control_depth / 60.0f32) / speed;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                self.tick(input, speed, depth);
            }
            [*l, *r] = self.noise.output(self.interpolation.frame(), precision);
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
