//! Console7Cascade · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Serial<State, 1, 96000>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    cascade: console::Cascade,
}

const RESONANCE: [f64; 5] = [3.19622661, 1.10134463, 0.70710678, 0.56116312, 0.50623256];

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.cascade.tune(rate, params[0], RESONANCE);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = self.cascade.process(input);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn rate_changes_let_an_impulse_die_away() {
    use airwindows_validation::checks::assert_rate_decay;
    let controls = [1.];
    for low in [1, 2] {
        assert_rate_decay::<State, _>(&controls, [(44_100, low), (192_000, 1)], 1e-6);
    }
}
