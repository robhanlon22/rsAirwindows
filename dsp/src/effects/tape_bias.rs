//! TapeBias · Airwindows (MIT)
use crate::tape;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("TapeBias", "rstpbs", &[Parameter::new("Bias", 0.5)]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    history: [tape::BiasHistory; 2],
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
        let bias = tape::Bias::new(params[0], crate::math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| bias.apply(input[i], &mut self.history[i]));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
