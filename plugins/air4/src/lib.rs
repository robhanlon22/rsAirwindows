//! Air4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, air, console, math, noise};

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
    channels: [air::Predictor; 2],
    previous: [f64; 2],
}

fn darken(x: f64, previous: &mut f64, threshold: f64, ratio: f64) -> f64 {
    let slew = threshold * (*previous * *previous).cos();
    let history = math::release_near_dc(*previous, threshold);
    *previous = console::channel::limit(x.clamp(-1.0, 1.0), history, slew).clamp(-1.0, 1.0);
    x * (1.0 - ratio) + *previous * ratio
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
        let scale = math::scale(rate);
        let gains = air::Gains::new(params[0], params[1], scale);
        let threshold = f64::from(params[2]).powf(2.0) / scale;
        let ratio = f64::from(params[3]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let sample = self.channels[i].process(input[i], &gains);
                darken(sample, &mut self.previous[i], threshold, ratio)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
