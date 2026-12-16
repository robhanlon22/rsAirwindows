//! MatrixVerb · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    reverb::modulated::{Settings, Tank},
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
struct State(Tank);

impl Kernel<7> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [filter, damping, speed, vibrato, room, flavor, wet] = params.map(f64::from);
        let settings = Settings {
            cutoff: (filter * 9000.0 + 1000.0) / sample_rate,
            size: room.powf(2.0) * 90.0 + 10.0,
            damping: damping * 0.5,
            speed: 0.06 + speed,
            vibrato: (0.027 + vibrato.powf(3.0)) * 100.0,
            cross: ((flavor - 0.5) * 2.0).powf(3.0) * 0.5,
            wet,
        };
        self.0.render(precision, &settings, left, right);
    }
}
