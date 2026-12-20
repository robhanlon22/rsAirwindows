//! ZNotch2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{
    Notch,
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
    type Response = Notch;

    const RESONANCE: f64 = 0.6180339887498949;

    fn frequency(control: f64, rate: f64) -> f64 {
        f64::powf(control, 3.0) * 4700.0 / rate + 0.0009963
    }

    fn clip_factor(control: f64) -> f64 {
        0.91 - (1.0 - control) * 0.15
    }
}
