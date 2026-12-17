//! VoiceTrick · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, capacitor::Rotation, math, noise, ramp::Chase};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    tone: Chase,
    rotation: Rotation,
    lowpass: [f64; 6],
    noise: noise::Stereo,
}

impl State {
    fn lowpass_mono_sum(&mut self, mut mono: f64, tone: f64) -> f64 {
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
            let filtered = self.lowpass_mono_sum((left + right) * 0.5, tone);
            [*l, *r] = self.noise.output([-filtered, filtered], precision);
        }
    }
}
