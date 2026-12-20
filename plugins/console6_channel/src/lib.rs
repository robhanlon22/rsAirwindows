//! Console6Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, ramp};

airwindows_dsp::plugin!(stereo, ramp::Continuous<State, 1>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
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
        let gain = f64::from(params[0]);
        for (l, r) in left.iter_mut().zip(right) {
            let output = self.noise.input(*l, *r).map(|sample| encode(sample * gain));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

fn encode(sample: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0);
    x * (2.0 - x.abs())
}
