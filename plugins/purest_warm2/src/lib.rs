//! PurestWarm2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, biquad, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Serial<State, 2, 96000>, 2>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    filter: biquad::Ultrasonic,
    noise: noise::Stereo,
}

fn warm(sample: f64, amount: f64) -> f64 {
    (sample * 1.57079634 * amount).sin() / 1.57079634 + sample * (1.0 - amount)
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
        let [positive, negative] = params.map(f64::from);
        self.filter.configure(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = self.filter.process(input);
            let output = filtered.map(|mut x| {
                if x > 0.0 {
                    x = warm(x, positive);
                }
                if x < 0.0 {
                    x = warm(x, negative);
                }
                x
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[0.; 2],
        [(44_100, 4), (192_000, 1)],
        1e-06,
    );
}
