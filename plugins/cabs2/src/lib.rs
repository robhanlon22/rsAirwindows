//! Cabs2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::angle, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    cuts: angle::StereoCuts,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [low, high] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let cutoffs = angle::cutoffs(low, high, scale);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = self.cuts.process_at(dry, cutoffs, sample_rate);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
