//! XNotch · Airwindows (MIT)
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
    const MODE: Mode = Mode::Notch;

    fn tune(rate: f64, freq: f32, nuke: f32) -> (f64, Shape) {
        let frequency = (f64::from(freq).powf(3.0) * 20000.0 / rate).max(0.0003);
        (
            frequency,
            Shape::Notch(1.0 + f64::from(nuke).powf(3.0) * 2.0),
        )
    }
}
