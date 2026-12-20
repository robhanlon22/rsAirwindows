//! EverySlew · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, slew, stages::StereoDepth};

// Preserve the direct signal during subtraction and partial wet blends.
impl airwindows_dsp::resample::Direct<4> for State {
    fn direct(input: [f64; 2], p: &[f32; 4]) -> [f64; 2] {
        input.map(|x| x * (2. - 2. * f64::from(p[3])).min(1.))
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 4>;
type Smoothed = airwindows_dsp::ramp::Continuous<
    Clocked,
    4,
    { u64::MAX },
    airwindows_dsp::ramp::Reversible<0b0100>,
>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Default)]
struct State {
    depth: StereoDepth<10>,
    stages: [slew::Stage; 10],
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[amount, depth, halo, mix] = params;
        let limits = slew::thresholds(amount, rate);
        let skip = ((1.0 - f64::from(depth)) * 9.99) as usize;
        // Store the last stage first so reducing depth removes a suffix.
        let count = self.stages.len() - skip;
        let active = self.depth.active_with(
            &mut self.stages,
            count,
            [left, right],
            slew::Stage::attenuate,
        );
        let curve = slew::Curve::Halo(f64::from(halo));
        let wet = f64::from(mix) * 2.0 - 1.0;
        let dry = (2.0 - f64::from(mix) * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            for (stage, &threshold) in active.iter_mut().rev().zip(&limits[skip..]) {
                frame = stage.predict(frame, threshold, &curve);
            }
            frame = std::array::from_fn(|i| frame[i] * wet + input[i] * dry);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<State, _>([0.84, 1., 0.16, 1.], 1);
}
