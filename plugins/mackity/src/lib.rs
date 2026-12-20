//! Mackity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::mackity::Input, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Serial<State, 2, 44100>, 2>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    input: Input,
    noise: noise::Stereo,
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
        let drive = self.input.tune(params[0], rate);
        let pad = f64::from(params[1]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let output = self.input.process(input, &drive).map(|x| x * pad);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn rate_changes_let_an_impulse_die_away() {
    use airwindows_validation::checks::assert_rate_decay;
    let controls = [0.1, 1.];
    for low in [1, 2] {
        assert_rate_decay::<State, _>(&controls, [(44_100, low), (192_000, 1)], 0.001);
    }
}
