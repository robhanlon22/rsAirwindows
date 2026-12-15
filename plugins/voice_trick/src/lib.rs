//! VoiceTrick · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("VoiceTrick", "rsvtrk", &[Parameter::new("Tone", 1.0)]);

use airwindows_dsp::capacitor::{Controls, Rotation};

#[derive(Default)]
struct State {
    controls: Controls,
    rotation: Rotation,
    lowpass: [f64; 6],
    noise: noise::Stereo,
}

impl State {
    fn filter_voice(&mut self, mut mono: f64, tone: f64) -> f64 {
        for i in self.rotation.advance() {
            self.lowpass[i] = self.lowpass[i] * (1.0 - tone) + mono * tone;
            mono = self.lowpass[i];
        }
        mono
    }
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let speeds = self.controls.chase(f64::from(params[0]), 0.0, 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let [left, right] = self.noise.input(*l, *r);
            let [tone, ..] = self.controls.advance(speeds);
            let voice = self.filter_voice((left + right) * 0.5, tone);
            [*l, *r] = self.noise.output([-voice, voice], precision);
        }
    }
}
