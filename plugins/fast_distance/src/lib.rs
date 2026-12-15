//! FastDistance · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    distance::{Depth, Distance},
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("FastDistance", "rsfdis", &[Parameter::new("Distnce", 0.0)]);

#[derive(Default)]
struct State {
    distance: Distance,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let depth = Depth::new(params[0]);
        let step = (1.0 / math::scale(sample_rate)) as f32;
        for (l, r) in left.iter_mut().zip(right) {
            if self.distance.advance(step) {
                self.distance.push(self.noise.input(*l, *r), &depth);
            }
            [*l, *r] = self
                .noise
                .output_decorrelated(self.distance.frame(), precision);
        }
    }
}
