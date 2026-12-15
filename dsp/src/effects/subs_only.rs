//! SubsOnly · Airwindows (MIT)
use crate::{Descriptor, Kernel, listening::SubsOnly};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("SubsOnly", "rssbon", &[]);

#[derive(Debug, Default)]
struct State {
    left: SubsOnly,
    right: SubsOnly,
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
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
