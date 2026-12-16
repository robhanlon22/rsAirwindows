//! Cabs2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, filters::angle, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Cabs2",
    "rscab2",
    &[
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Hipass", 0.0),
    ],
);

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
            let frame = self.cuts.process(dry, cutoffs);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
