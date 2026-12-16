//! XBandpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::Descriptor;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

use airwindows_dsp::filters::{
    Bandpass,
    drive::{Shape, XFilter, XTuning},
};

type State = XFilter<Profile>;

#[derive(Default)]
struct Profile;

impl XTuning for Profile {
    type Response = Bandpass;

    fn tune(rate: f64, freq: f32, nuke: f32) -> (f64, Shape) {
        let frequency = (f64::from(freq).powf(4.0) * 20000.0 / rate).max(0.00005);
        (
            frequency,
            Shape::Resonant {
                input: 0.768 + frequency * f64::from(nuke) * 37.0,
                drive: 1.0,
                compensation: frequency.sqrt() * 6.4,
            },
        )
    }
}
