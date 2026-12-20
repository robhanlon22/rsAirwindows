//! Smooth · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 3, State, 44100>,
        3,
    >,
    metadata::METADATA
);

#[derive(Debug)]
struct Stage {
    previous: f64,
    gain: f64,
}

impl Default for Stage {
    fn default() -> Self {
        Self {
            previous: 0.,
            gain: 1.0,
        }
    }
}

impl Stage {
    fn process(&mut self, x: f64, ratio: f64, chase: f64) -> f64 {
        let slew = (x - std::mem::replace(&mut self.previous, x)).abs();
        // Update the previous sample even with the detector disabled
        // so the first slew on reactivation spans just one design period.
        if chase == 0.0 {
            self.gain = math::release_to_unity(self.gain);
            return x * self.gain;
        }
        if chase < math::NEAR_DC {
            self.gain = 1.0 + math::release_near_dc(self.gain - 1.0, chase);
        }
        let target = 1.0 - (slew * ratio).sin();
        let gain = self.gain * (1.0 - chase) + target * chase;
        // A repeated slew can hold the target at zero indefinitely.
        self.gain = if gain < 1.0e-100 { 0.0 } else { gain.min(1.0) };
        x * self.gain
    }
}

#[derive(Debug, Default)]
struct State {
    stages: [[Stage; 2]; 5],
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<3> for State {
    fn direct(input: [f64; 2], params: &[f32; 3]) -> [f64; 2] {
        let gain = 1.
            + f64::from(params[2])
                * ((1. + f64::from(params[0]).powi(2) * 1.6) * f64::from(params[1]) - 1.);
        input.map(|x| x * gain)
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [smooth, output, wet] = params.map(f64::from);
        let amount = smooth.powf(2.0);
        let makeup = (1.0 + amount * 1.6) * output;
        let ratio = amount * 24.0;
        let chase = amount * 0.083;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let mut frame = dry;
            for [left, right] in &mut self.stages {
                frame[0] = left.process(frame[0], ratio, chase);
                frame[1] = right.process(frame[1], ratio, chase);
            }
            let processed = frame.map(|x| x * makeup);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_smooth_releases_all_five_gains_without_forgetting_the_input() {
        let rate = 44100.;
        {
            for amount in [0., 0.001] {
                let mut state = State::default();
                let mut live = std::array::from_fn::<_, 1024, _>(|i| {
                    // Drive the first stage into its deepest reduction: a
                    // measured difference near pi/48 per design tick.
                    let level = 0.03125;
                    if i % 2 == 0 { level } else { -level }
                });
                state.render(
                    Precision::Double,
                    rate,
                    &[1., 1., 1.],
                    &mut live,
                    &mut [0.; 1024],
                );
                assert!(live[1023].abs() < 0.001);
                let mut tail = vec![0.125; 32768];
                state.render(
                    Precision::Double,
                    rate,
                    &[amount, 1., 1.],
                    &mut tail,
                    &mut vec![-0.125; 32768],
                );
                assert!((tail[32767] - 0.125).abs() < 1e-6);
                if amount == 0. {
                    for stages in &mut state.stages {
                        for (stage, level) in stages.iter_mut().zip([0.125, -0.125]) {
                            assert_eq!(stage.previous, level);
                            assert_eq!(stage.gain, 1.);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn repeated_slews_cannot_park_the_gain_in_the_subnormal_range() {
        let mut stage = Stage::default();
        let low = 0.0625 - std::f64::consts::FRAC_PI_2 / 24.;
        for sample in [0.0625, low].into_iter().cycle().take(9000) {
            stage.process(sample, 24., 0.083);
            assert!(!stage.gain.is_subnormal());
        }
        assert_eq!(stage.gain, 0.);
        assert!(stage.process(low, 24., 0.083).abs() > 0.);
    }
}
