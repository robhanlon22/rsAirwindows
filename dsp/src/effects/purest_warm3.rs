//! PurestWarm3 · Airwindows (MIT)
use crate::console::purest::Compensation;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestWarm3", "rspuwo", &[Parameter::new("Asym", 0.5)]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    compensation: [Compensation; 2],
}

fn bias(sample: f64, asymmetry: f64) -> f64 {
    let x = sample * asymmetry;
    (x * x * -0.166666666666666 * (x * x) + x) / asymmetry
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let asymmetry = (f64::from(params[0]) - 0.5) * 8.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = if asymmetry == 0.0 {
                input
            } else {
                std::array::from_fn(|i| {
                    self.compensation[i].apply(input[i], bias(input[i], asymmetry))
                })
            };
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
