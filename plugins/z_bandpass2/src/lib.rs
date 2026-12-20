//! ZBandpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{
    Bandpass,
    z::{Filter, Tuning},
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::filters::z::Clocked<Filter<Profile>>, 4>,
    metadata::METADATA
);

#[derive(Default)]
struct Profile;

impl Tuning for Profile {
    type Response = Bandpass;

    const RESONANCE: f64 = 0.314;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 4.0) * 14300.0 / rate + 0.00079
    }

    fn clip_factor(control: f64) -> f64 {
        1.0 - (1.0 - control) * 0.304
    }
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<Filter<Profile>, _>(
        &[1.; 4],
        [(44_100, 1), (192_000, 3)],
        0.001,
    );
}
