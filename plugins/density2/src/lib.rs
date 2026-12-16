//! Density2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, antialias, console, math, noise};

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
    noise: noise::Stereo,
    channels: [Channel; 2],
}

#[derive(Default)]
struct Channel {
    residual: antialias::Residual,
    bass: [f64; 2],

    last: f64,
}

impl Channel {
    fn process(&mut self, x: f64, amount: f64, curve: &console::curve::Density) -> f64 {
        let midpoint = self.residual.midpoint(x);
        let half = self.correct(midpoint, 1, amount, curve);
        let full = self.correct(x, 0, amount, curve);
        let sample = x + (full + half + self.last) / 1.187;
        self.last = full / 2.0;
        sample
    }

    fn correct(
        &mut self,
        x: f64,
        bank: usize,
        amount: f64,
        curve: &console::curve::Density,
    ) -> f64 {
        let filtered = console::channel::highpass(x, &mut self.bass[bank], amount);
        let delta = curve.process(filtered) - x;
        self.residual.push(delta, bank)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, cutoff, trim, wet] = params.map(f64::from);
        let amount = cutoff.powf(3.0) / math::scale(rate);
        let curve = console::curve::Density::new(drive);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let processed: [f64; 2] =
                std::array::from_fn(|i| self.channels[i].process(input[i], amount, &curve) * trim);
            let output = std::array::from_fn(|i| input[i] * (1.0 - wet) + processed[i] * wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
