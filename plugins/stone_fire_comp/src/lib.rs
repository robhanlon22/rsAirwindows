//! StoneFireComp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, filters::kalman, math, noise};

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

use airwindows_dsp::linked::pop::{Compression, Compressor};
struct Band {
    settings: Compression,
    trim: f64,
}
impl Band {
    fn new(threshold: f32, attack: f32, release: f32, trim: f32, scale: f64) -> Self {
        Self {
            settings: Compression::new(threshold, attack, release, scale),
            trim: (f64::from(trim) * 2.0).powf(3.0),
        }
    }
    fn compress(&self, samples: [f64; 2], compressor: &mut Compressor, ratio: f64) -> [f64; 2] {
        let gain = compressor.gains(samples, &self.settings);
        std::array::from_fn(|i| {
            samples[i] * ((1.0 - ratio) * self.trim.min(1.0) + gain[i] * ratio * self.trim)
        })
    }
}
#[derive(Default)]
struct State {
    crossover: [kalman::Predictor; 2],
    fire: Compressor,
    stone: Compressor,
    noise: noise::Stereo,
}
impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[fire, fa, fr, ft, stone, sa, sr, st, range, ratio] = params;
        let scale = math::scale(sample_rate);
        let high = Band::new(fire, fa, fr, ft, scale);
        let low = Band::new(stone, sa, sr, st, scale);
        let cutoff = 1.0 - f64::from(range).powf(2.0) / scale;
        let ratio = 1.0 - (1.0 - f64::from(ratio)).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let stone = std::array::from_fn(|i| self.crossover[i].process(dry[i], cutoff) * 0.777);
            let fire = std::array::from_fn(|i| dry[i] - stone[i]);
            let high = high.compress(fire, &mut self.fire, ratio);
            let low = low.compress(stone, &mut self.stone, ratio);
            [*l, *r] = self
                .noise
                .output([low[0] + high[0], low[1] + high[1]], precision);
        }
    }
}
