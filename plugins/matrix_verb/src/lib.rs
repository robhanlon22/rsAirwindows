//! MatrixVerb · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    reverb::modulated::{Cutoff, Settings, Tank},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 7, airwindows_dsp::reverb::SendGain<6>>;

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
            cutoff: Cutoff::Swept((filter * 9000.0 + 1000.0) / 44100.),
            size: room.powf(2.0) * 90.0 + 10.0,
            damping: damping * 0.5,
            speed: 0.06 + speed,
            vibrato: (0.027 + vibrato.powf(3.0)) * 100.0,
            cross: ((flavor - 0.5) * 2.0).powf(3.0) * 0.5,
            wet,
        };
        self.0
            .render(precision, sample_rate, &settings, left, right);
    }
}
