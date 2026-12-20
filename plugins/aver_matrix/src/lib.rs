//! AverMatrix · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{Fir, Weights},
    noise,
    stages::StereoDepth,
    vinyl::weights,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<State, 3, 0b111>;

#[derive(Default)]
struct State {
    stages: [[Fir<64, 1>; 2]; 10],
    depth: StereoDepth<10>,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [average, depth, mix] = params.map(f64::from);
        let weights = Weights::audio(rate, 44100., weights::<10>(average * 9. + 1.));
        let depth = depth * 9. + 1.;
        let whole = depth as usize;
        let fraction = depth.fract();
        // Keep the next stage warm at integer settings. The tenth stage
        // is the last one that can contribute to the output.
        let count = (whole + 1).min(self.stages.len());
        let stages = self
            .depth
            .active(&mut self.stages, count, [left, right], Fir::attenuate);
        let (full, last) = stages.split_at_mut(whole);
        let wet = mix * 2. - 1.;
        let dry = (1. - wet).min(1.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            for stage in full.iter_mut() {
                frame = std::array::from_fn(|ch| stage[ch].process([frame[ch]], &weights)[0]);
            }
            if let Some(next) = last.first_mut() {
                frame = std::array::from_fn(|ch| {
                    let filtered = next[ch].process([frame[ch]], &weights)[0];
                    frame[ch] * (1. - fraction) + filtered * fraction
                });
            }
            let output = std::array::from_fn(|ch| frame[ch] * wet + input[ch] * dry);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<State, _>([1., 1., 1.], 1);
}
