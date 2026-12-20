//! Srsly3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::srsly::Spatial, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 6>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    spatial: Spatial,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [center, space, level, q, nonlinear, wet] = params.map(f64::from);
        let tuning = self
            .spatial
            .prepare(rate, center, space, q, nonlinear.powf(2.0));

        let mut side_gain = space * 2.0;
        let mid_gain = (center * 2.0 / side_gain.max(1.0)).min(1.0);
        if side_gain > 1.0 {
            side_gain *= side_gain;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let correction = self.spatial.correction(dry, &tuning);
            let mid = (dry[0] + dry[1]) * mid_gain;
            let side = (dry[0] - dry[1]) * side_gain;
            let field = [(mid + side) / 2.0, (mid - side) / 2.0];
            let output = std::array::from_fn(|ch| (field[ch] + correction[ch]) * level);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[0.5, 0.5, 1., 0.5, 0., 1.],
        [(44_100, 1), (192_000, 3)],
        1e-06,
    );
}
