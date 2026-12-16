//! VoiceTrick · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, capacitor::Rotation, math, noise, ramp::Chase,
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
struct State {
    tone: Chase,
    rotation: Rotation,
    lowpass: [f64; 6],
    noise: noise::Stereo,
}

impl State {
    fn filter_voice(&mut self, mut mono: f64, tone: f64) -> f64 {
        for i in self.rotation.advance() {
            self.lowpass[i] = math::one_pole(self.lowpass[i], mono, tone);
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
        self.tone.set(f64::from(params[0]).powf(2.));
        for (l, r) in left.iter_mut().zip(right) {
            let [left, right] = self.noise.input(*l, *r);
            let tone = self.tone.advance();
            let voice = self.filter_voice((left + right) * 0.5, tone);
            [*l, *r] = self.noise.output([-voice, voice], precision);
        }
    }
}
