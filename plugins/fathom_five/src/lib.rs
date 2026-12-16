//! FathomFive · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    bass::resonance::{Octave, lowpass},
    math, noise,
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
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    octave: Octave,
    root: f64,
    bump: f64,
    output: [f64; 2],
}

impl Channel {
    fn generate(&mut self, input: f64, frequency: f64, root: f64, sub: f64) -> f64 {
        self.octave.track(input);
        let low = lowpass(&mut self.root, input, frequency);
        let octave = self.octave.rectify(low);
        self.bump += (octave * sub + input * root) * frequency;
        math::cubic_feedback(&mut self.bump, frequency);
        let dc = frequency / 320.0;
        // A fixed step can cross zero every sample. Taper the step on
        // quiet signals so the integrator settles without a dead zone.
        self.bump = noise::flush_tiny(self.bump - (self.bump * 0.5).clamp(-dc, dc));
        let mut signal = self.bump * (0.01 / frequency + 1.0);
        for stage in &mut self.output {
            signal = lowpass(stage, signal, frequency);
        }
        signal
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [root, sub, frequency, mix] = params.map(f64::from);
        let frequency = 0.01 + frequency.powf(4.0) / rate * 32000.0;
        let wet = (mix * 2.0).min(1.0);
        let dry = (2.0 - mix * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            [*l, *r] = std::array::from_fn(|i| {
                input[i] * dry + self.channels[i].generate(input[i], frequency, root, sub) * wet
            });
        }
    }
}
