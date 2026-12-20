//! XHighpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::filters::drive::Smoothed<State>,
    metadata::METADATA
);

use airwindows_dsp::filters::{
    classic::Mode,
    drive::{Shape, XFilter, XTuning},
};

type State = airwindows_dsp::resample::Wet<XFilter<Profile>, 4, 3>;

#[derive(Default)]
struct Profile;

impl XTuning for Profile {
    const MODE: Mode = Mode::Highpass;

    fn tune(rate: f64, freq: f32, nuke: f32) -> (f64, Shape) {
        let frequency = (f64::from(freq).powf(5.0) * 20000.0 / rate).max(0.001);
        (frequency, Shape::Limit(1.0 - f64::from(nuke * freq.sqrt())))
    }
}
