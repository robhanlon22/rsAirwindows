//! AverMatrix · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Precision,
    delay::{Fir, Weights},
    noise, ramp,
    stages::StereoDepth,
    vinyl::weights,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = ramp::Continuous<ramp::Batched<State>, 3, 0b111>;

#[derive(Default)]
struct State {
    stages: [[Fir<64, 1>; 2]; 10],
    depth: StereoDepth<10>,
    noise: noise::Stereo,
}

impl ramp::Segments<3> for State {
    fn accepts_curve(rate: f64) -> bool {
        (rate / 44100.).fract() != 0.
    }
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 3>>,
    ) {
        let mut project = Weights::audio_curve(rate, 44100., segments.len());
        for (params, left, right) in segments {
            let [average, depth, mix] = params.map(f64::from);
            let weights = project(weights::<10>(average * 9. + 1.));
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
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<ramp::Batched<State>, _>([1., 1., 1.], 1);
}
