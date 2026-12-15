//! SubsOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Precision, listening::SubsOnly, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("SubsOnly", "rssbon", &[]);

#[derive(Debug, Default)]
struct State {
    left: SubsOnly,
    right: SubsOnly,
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let amount = SubsOnly::amount(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            *l = self.left.process(a, amount);
            *r = self.right.process(b, amount);
        }
    }
}
