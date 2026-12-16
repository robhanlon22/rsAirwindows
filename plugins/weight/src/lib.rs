//! Weight · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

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
    channels: [[Forecast; 8]; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Forecast {
    previous: f64,
    trend: f64,
}
impl Forecast {
    fn update(&mut self, input: f64, alpha: f64, beta: f64) -> f64 {
        let forecast = self.previous + self.trend;
        self.trend = beta * (input - self.previous) + (0.999 - beta) * self.trend;
        self.previous = alpha * input + (0.999 - alpha) * forecast;
        self.previous
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, weight] = params.map(f64::from);
        let target = (frequency + 0.53) * 0.2 / math::scale(rate).sqrt();
        let alpha = target.powf(4.0);
        let beta = alpha * (weight * 0.05 + 0.2).powf(2.0);
        let alpha = alpha + (1.0 - beta) * target.powf(3.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let mut low = input[i];
                for stage in &mut self.channels[i] {
                    low = stage.update(low, alpha, beta);
                }
                low * weight + input[i]
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
