//! ZHighpass · Airwindows (MIT)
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
    const MODE: Mode = Mode::Highpass;

    const RESONANCE: f64 = 1.0;
    const OUTPUT_FILTER: (f64, f64) = (15160.0, 0.7071);
    fn saturate(x: f64) -> f64 {
        x - x * x * x * x.abs() * 0.1768
    }
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64) {
        (freq.powf(4.0) * 9500.0 / rate + 0.00076, 1.0)
    }
}
