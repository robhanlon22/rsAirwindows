//! ZLowpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::filters::{
    Lowpass,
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
    type Response = Lowpass;

    const RESONANCE: f64 = 0.7071;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 3.0) * 18930.0 / rate + 0.00162
    }

    fn clip_factor(control: f64) -> f64 {
        1.212 - (1.0 - control) * 0.496
    }
}
