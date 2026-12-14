//! Tube · Airwindows (MIT)
use crate::console::{curve::Tube, Average};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Tube", "rstube", &[Parameter::new("TUBE", 0.0)]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    pre: Average,
    post: Average,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let oversampled = crate::math::scale(rate) > 1.9;
        let gain = 1.0 + f64::from(params[0]) * 0.2246161992650486;
        let tube = Tube::new(params[0], 5.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = if oversampled {
                self.pre.push(input)
            } else {
                input
            };
            let driven = filtered.map(|x| (x * gain).clamp(-1.0, 1.0));
            let shaped = driven.map(|x| tube.saturate(x));
            let output = if oversampled {
                self.post.push(shaped)
            } else {
                shaped
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
