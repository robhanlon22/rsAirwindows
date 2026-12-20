//! ZLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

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
    const MODE: Mode = Mode::Lowpass;

    const RESONANCE: f64 = 0.7071;

    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (
            freq.powf(3.0) * 18930.0 / rate + 0.00162,
            1.212 - (1.0 - freq) * 0.496,
        )
    }
}
