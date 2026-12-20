//! Pear2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, pear::Pole, ramp, stages::StereoDepth};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    depth: StereoDepth<16>,
    controls: ramp::Targets<3>,
    stages: [[Pole; 2]; 16],
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [frequency, nonlinear, poles, mix] = params.map(f64::from);
        let controls = self.controls.update_in(
            span,
            [frequency.powf(2.0).max(0.0001), nonlinear.powf(2.0), mix],
        );
        // Each original stereo stage occupied four history slots.
        let count = (poles.powf(3.0) * 16.0).ceil() as usize;
        let stages = self
            .depth
            .active(&mut self.stages, count, [left, right], Pole::attenuate);
        for (l, r, step) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            let [frequency, nonlinear, mix] = controls.at(step);
            for stage in stages.iter_mut() {
                for (pole, x) in stage.iter_mut().zip(&mut frame) {
                    let cutoff = (frequency * (1. + *x * nonlinear)).abs().min(1.);
                    *x = airwindows_dsp::pear::Tuning::new(cutoff, rate).apply(pole, *x);
                }
            }
            let wet = mix * 2.0 - 1.0;
            let dry = (2.0 - mix * 2.0).min(1.0);
            let output = std::array::from_fn(|ch| frame[ch] * wet + input[ch] * dry);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<State, _>([0.08, 0.5, 1., 1.], 2);
}
