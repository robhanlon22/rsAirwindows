//! UltrasonX · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, biquad, filters, noise};
use metadata::MODES;

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::resample::Serial<airwindows_dsp::filters::menu::Crossfade<State>, 1, 96000>,
    metadata::METADATA
);

#[derive(Default, Clone)]
struct State {
    filter: biquad::Stereo,
    rate: f64,
    noise: noise::Stereo,
}
impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = metadata::MODES;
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
        let frequency = 21000.0 / rate;
        let q = filters::limits::FIVE[4 - MODES.index(params[0])];
        if self.rate == rate {
            self.filter.tune_lowpass(frequency, q);
        } else {
            self.filter.retune::<filters::Lowpass>(frequency, q);
            self.rate = rate;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            [*l, *r] = self.noise.output(self.filter.frame([a, b]), precision);
        }
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<State, _>(
        &[0.],
        [(44_100, 4), (192_000, 1)],
        1e-06,
    );
}
