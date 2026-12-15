//! Exciter · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Exciter",
    "rsexci",
    &[Parameter::new("Freq", 0.6), Parameter::new("Excite", 0.0)],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    filter: biquad::Stereo,
}

fn tune(filter: &mut biquad::Stereo, frequency: f64, resonance: f64) {
    filter.tune_bandpass(frequency, resonance);
    // The feedback follows Q, but the feedforward numerator uses fixed gain.
    let k = (std::f64::consts::PI * frequency).tan();
    let norm = 1.0 / (1.0 + k / resonance + k * k);
    filter.a0 = k / 0.7071 * norm;
    filter.a2 = -filter.a0;
}

fn excite_band(x: f64, boost: f64) -> f64 {
    use std::f64::consts::PI;
    let driven = (x * boost).clamp(-PI, PI);
    ((driven - driven.sin()) * boost).clamp(-PI, PI).sin()
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[freq, excite] = params;
        let center = (f64::from(freq) * 7000.0 + 8000.0) / rate;
        let resonance = f64::from(freq + excite) + 0.7071;
        tune(&mut self.filter, center, resonance);
        let boost = f64::from(excite).powf(2.0) * 16.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let band = [self.filter.left(input[0]), self.filter.right(input[1])];
            let output =
                std::array::from_fn(|i| (input[i] - excite_band(band[i], boost)).clamp(-1.0, 1.0));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
