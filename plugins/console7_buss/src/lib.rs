//! Console7Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Serial<State, 1, 96000>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    gain: console::Chase<64>,
    pre: console::Lowpass,
    post: console::Lowpass,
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
        self.gain.set_fader(f64::from(params[0]) * 1.03);
        self.pre.tune(20000.0 / rate, 0.6180339887498949);
        self.post.tune(20000.0 / rate, 0.5);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance().sqrt();
            let decoded = self
                .pre
                .filter(input)
                .map(|x| console::curve::seven_buss(x * gain));
            let output = self.post.filter(decoded).map(|x| x * gain);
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
