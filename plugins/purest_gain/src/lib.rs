//! PurestGain · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, purest};
use metadata::GAIN;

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

#[derive(Default)]
struct State(purest::Gain);

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, fade] = params.map(f64::from);
        let db = GAIN.plain(gain);
        let speed = 4000.0;
        self.0.apply(precision, db, fade, speed, left, right);
    }
}

#[cfg(test)]
#[test]
fn malformed_blocks_do_not_modify_audio_or_advance_state() {
    let mut fx = (DESCRIPTOR.create)();
    let mut left = [0.5; 2];
    let mut right = [-0.5; 2];
    fx.process(44100., &[f32::NAN, 1.0], &mut left, &mut right);
    fx.process(44100., &[], &mut left, &mut right);
    fx.process(44100., &[0., 0.], &mut left, &mut right[0..1]);
    fx.process(0., &[0., 0.], &mut left, &mut right);
    fx.process(44100., &[0.5, 1.], &mut left, &mut right);
    assert_eq!((left, right), ([0.5; 2], [-0.5; 2]));
}
