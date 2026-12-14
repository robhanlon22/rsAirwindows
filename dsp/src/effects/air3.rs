//! Air3 · Airwindows (MIT)
use crate::air;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Air3",
    "rsaiyt",
    &[Parameter::new("Air", 0.5), Parameter::new("Gnd", 0.5)],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    channels: [air::Predictor; 2],
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = crate::math::scale(rate);
        let gains = air::Gains::new(params[0], params[1], scale);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| self.channels[i].process(input[i], &gains));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
