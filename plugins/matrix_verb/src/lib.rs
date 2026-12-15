//! MatrixVerb · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::reverb::modulated::{Settings, Tank};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MatrixVerb",
    "rsmxvb",
    &[
        Parameter::new("Filter", 1.0),
        Parameter::new("Damping", 0.0),
        Parameter::new("Speed", 0.0),
        Parameter::new("Vibrato", 0.0),
        Parameter::new("RmSize", 0.5),
        Parameter::new("Flavor", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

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
