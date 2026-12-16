//! Coils2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients, Lowpass},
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

#[derive(Debug, Default)]
struct Channel {
    core: TransposedState,
    lowpass: TransposedState,
    hysteresis: f64,
}

struct Settings {
    core: Option<Coefficients>,
    lowpass: Option<Coefficients>,
    amount: f64,
    scale: f64,
}

impl Channel {
    fn saturate(&mut self, mut difference: f64, amount: f64) -> f64 {
        self.hysteresis = self.hysteresis * (1.0 - amount) + difference * amount;
        if self.hysteresis.abs() < 1.18e-37 {
            self.hysteresis = 0.0;
        } else {
            difference -= self.hysteresis;
        }
        self.hysteresis = self.hysteresis.clamp(-1.571, 1.571);
        difference.clamp(-1.571, 1.571).sin() - self.hysteresis.sin()
    }

    fn process(&mut self, x: f64, settings: &Settings) -> f64 {
        let core = settings
            .core
            .map_or(x, |tuning| self.core.bandpass(x, tuning));
        let mut difference = (x - core) / settings.scale;
        if let Some(tuning) = settings.lowpass {
            difference = self.lowpass.filter(difference, tuning);
        }
        core + self.saturate(difference, settings.amount) * settings.scale
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [saturation, cheapness, wet] = params.map(f64::from);
        let resonance = 0.01 + cheapness.powf(2.0) * 0.5;
        let core = 600.0 / rate;
        let lowpass = (21890.0 - resonance * 890.0) / rate;
        let settings = Settings {
            core: (core < 0.49999).then(|| Coefficients::tune::<Bandpass>(core, resonance)),
            lowpass: (lowpass < 0.49999).then(|| Coefficients::tune::<Lowpass>(lowpass, 0.89)),
            amount: resonance / math::scale(rate),
            scale: (1.0 - saturation).powf(2.0).max(0.0001),
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| self.channels[ch].process(dry[ch], &settings));
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
