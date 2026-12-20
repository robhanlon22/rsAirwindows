//! ZNotch · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::filters::drive::Smoothed<State>,
    metadata::METADATA
);

use airwindows_dsp::filters::{
    classic::Mode,
    drive::{ZFilter, ZTuning},
};

type State = airwindows_dsp::filters::z::Clocked<ZFilter<Profile>>;

#[derive(Default)]
struct Profile;

impl ZTuning for Profile {
    const MODE: Mode = Mode::Notch;

    const RESONANCE: f64 = 0.6180339887498949;

    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(3.0) * 4700.0 / rate + 0.0009963,
            0.91 - (1.0 - freq) * 0.15,
        )
    }
}
