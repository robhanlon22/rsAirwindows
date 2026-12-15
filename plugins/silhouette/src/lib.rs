//! Silhouette · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, listening::Silhouette, math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Silhouette", "rssilh", &[Parameter::new("Dry/Wet", 0.0)]);

#[derive(Debug, Default)]
struct State {
    left: Silhouette,
    right: Silhouette,
    previous: [f64; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let wet = f64::from(params[0]).powf(5.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = [
                self.left
                    .process(dry[0], &mut self.previous[0], &mut self.noise.left),
                self.right
                    .process(dry[1], &mut self.previous[1], &mut self.noise.right),
            ];
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
