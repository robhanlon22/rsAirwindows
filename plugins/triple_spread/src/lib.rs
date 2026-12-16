//! TripleSpread · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    pitch::{Shifter, Tuning},
};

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
struct State(Shifter);
impl Kernel<3> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[spread, tightness, mix] = params;
        let speed = (f64::from(spread) * 2.0 - 1.0) * 0.041666666666667;
        let tuning = Tuning {
            speeds: [speed, -speed],
            tightness,
            feedback: 0.0,
            wet: f64::from(mix),
        };
        self.0.render(precision, tuning, left, right);
    }
}
