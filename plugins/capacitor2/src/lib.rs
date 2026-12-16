//! Capacitor2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    capacitor::{Bank, Controls},
    noise,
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
    bank: Bank,
    controls: Controls,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [low, high, amount, wet] = params.map(f64::from);
        let nonlinearity = 1.0 + (1.0 - amount) * 6.0;
        let trim = 1.5 / nonlinearity.cbrt();
        self.controls.set(low, high, wet);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let [low, high, wet] = self.controls.advance();

            let scale = input.map(|x| (2.0 - (x + nonlinearity) / nonlinearity).abs());
            // Negative peaks can push either coefficient above two. Bound
            // the overshoot so each stage still loses at least half its history.
            let cutoff = |base: f64| scale.map(|s| (base * s).min(1.5));
            let filtered = self.bank.process(input, cutoff(low), cutoff(high));
            let frame = std::array::from_fn(|i| input[i] * (1.0 - wet) + filtered[i] * trim * wet);

            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
