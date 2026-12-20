//! ZBandpass · Airwindows (MIT)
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
    const MODE: Mode = Mode::Bandpass;

    const RESONANCE: f64 = 0.314;
    const SCALE_FIRST: bool = false;
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(4.0) * 14300.0 / rate + 0.00079,
            1.0 - (1.0 - freq) * 0.304,
        )
    }
}
