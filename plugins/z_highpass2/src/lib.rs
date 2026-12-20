//! ZHighpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{
    Highpass,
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
    type Response = Highpass;

    const RESONANCE: f64 = 1.0;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 4.0) * 9500.0 / rate + 0.00076
    }

    fn clip_factor(_: f64) -> f64 {
        1.0
    }
}
