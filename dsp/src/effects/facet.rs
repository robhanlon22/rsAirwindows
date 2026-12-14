//! Facet · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Facet", "rsfcet", &[Parameter::new("Facet", 1.0)]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
}

fn bend(x: f64, knee: f64) -> f64 {
    if x > knee {
        (x - knee) * knee + knee
    } else if x < -knee {
        (x + knee) * knee - knee
    } else {
        x
    }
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
        let knee = f64::from(params[0]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = input.map(|x| bend(x, knee));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
