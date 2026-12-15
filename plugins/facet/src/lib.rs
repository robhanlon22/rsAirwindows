//! Facet · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Facet", "rsfcet", &[Parameter::new("Facet", 1.0)]);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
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
        precision: Precision,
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
