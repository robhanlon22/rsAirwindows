//! PurestConsole2Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Serial<State, 0, 96000>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    ultrasonic: console::Lowpass,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let cutoff = 30000.0 / rate;
        let filter = cutoff < 0.49999;
        if filter {
            self.ultrasonic.tune(cutoff, std::f64::consts::GOLDEN_RATIO);
        } else if !left.is_empty() {
            self.ultrasonic.bypass();
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bandlimited = if filter {
                self.ultrasonic.filter(input)
            } else {
                input
            };
            let output = bandlimited.map(console::curve::arcsine);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rate_changes_let_an_impulse_die_away() {
        use airwindows_validation::checks::assert_rate_decay;
        let controls = [];
        assert_rate_decay::<State, _>(&controls, [(64_000, 2), (192_000, 1)], 1e-6);
    }
    #[test]
    fn bypass_at_lower_rates_releases_the_ultrasonic_stage() {
        let mut kernel = State::default();
        let mut run = |rate, n, input| {
            let mut left = vec![input; n];
            let mut right = left.clone();
            kernel.render(Precision::Double, rate, &[], &mut left, &mut right);
            left[0]
        };
        assert!(run(96_000., 1, 0.125).abs() > 0.001);
        run(44_100., 65_536, 1e-20);
        assert!(run(96_000., 1, 1e-20).abs() < 1e-6);
    }
}
