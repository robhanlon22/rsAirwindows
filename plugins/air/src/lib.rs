//! Air · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    air::{Pair, Triplet},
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
    noise: noise::Stereo,
    channels: [Channel; 2],
}

#[derive(Default)]
struct Channel {
    high: Pair,
    low: [Pair; 2],
    middle: Triplet,
}
impl Channel {
    fn process(&mut self, x: f64, [high, middle, low]: [f64; 3], damping: f64) -> f64 {
        let mut correction = self.middle.process(x, middle, damping);
        correction += self.low[self.high.bank()].process(x, low, damping);
        correction += self.high.process(x, high, damping);
        x + correction
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, middle, low, q, pad, wet] = params.map(f64::from);
        let intensity = |x: f64| -(x * 2.0 - 1.0).powf(3.0);
        let levels = [
            intensity(high) * 2.0,
            intensity(middle),
            intensity(low) / 2.0,
        ];
        let damping = 2.1 - q;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let processed =
                std::array::from_fn(|i| self.channels[i].process(input[i], levels, damping) * pad);
            let output = math::mix(input, processed, wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
