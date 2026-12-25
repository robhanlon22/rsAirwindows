//! Console7Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Serial<State, 1, 96000>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    gain: console::Chase<64>,
    pre: console::Lowpass,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.gain
            .set_fader(f64::from(params[0]) * 1.272019649514069);
        self.pre
            .tune(20000.0 / rate, std::f64::consts::GOLDEN_RATIO);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let drive = gain.powf(3.0);
            let output = self.pre.filter(input).map(|x| {
                let shaped = console::curve::seven_channel(x * drive);
                if gain == 0.0 { shaped } else { shaped / gain }
            });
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
