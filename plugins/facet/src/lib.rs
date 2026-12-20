//! Facet · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 1>, metadata::METADATA);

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
