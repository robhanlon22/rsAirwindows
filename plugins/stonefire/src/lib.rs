//! Stonefire · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, air, filters::kalman, noise, ramp, resample};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<resample::Calibrated<State, 4>, 4, 0b1111, ramp::Reversible<1>>,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    air: [air::Predictor; 2],
    bass: [kalman::Predictor; 2],
    noise: noise::Stereo,
}
fn gain(level: f64, exponent: f64) -> f64 {
    if level < 1. {
        1. - (1. - level).powf(2.)
    } else {
        level.powf(exponent)
    }
}

// The Air predictor feeds the Kalman predictor. Run both on one
// clock and subtract just the predicted bands from the host input.
impl resample::Direct<4> for State {
    fn direct(input: [f64; 2], p: &[f32; 4]) -> [f64; 2] {
        let air = gain(f64::from(p[0]) * 2., 4.);
        input.map(|x| x * air)
    }

    fn finish(output: [f64; 2]) -> [f64; 2] {
        <air::Foreground as resample::Direct<4>>::finish(output)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tuning = air::Tuning::new(1.);
        let [air, fire, stone, range] = params.map(f64::from);
        let treble = gain(air * 2., 4.);
        let [mid, bass] = [fire, stone].map(|level| gain(level * 2., 2.));
        let range = 1. - range.powf(2.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let ground = self.air[i].ground(input[i], &tuning);
                let low = self.bass[i].process(ground, range) * 0.777;
                air::mix(input[i], ground, treble, low * bass + (ground - low) * mid)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
