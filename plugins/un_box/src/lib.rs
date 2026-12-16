//! UnBox · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console, math, noise, vinyl};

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
    pre: [[f64; 5]; 2],
    post: [f64; 10],
    bass: [f64; 2],
}

fn average<const N: usize>(history: &mut [f64; N], sample: f64, weights: &[f64; N]) -> f64 {
    history.rotate_right(1);
    history[0] = sample;
    let mut sum = sample * weights[0];
    for i in 1..N {
        sum += history[i] * weights[i];
    }
    sum
}

impl Channel {
    fn saturate(&mut self, x: f64, width: f64, weights: &[f64; 5]) -> f64 {
        let first = average(&mut self.pre[0], x, weights);
        let second = average(&mut self.pre[1], first, weights);
        let driven = (second * width).clamp(-1.2533141373155, 1.2533141373155);
        console::curve::spiral(driven) / width
    }

    fn highpass(&mut self, delta: f64, amount: f64, weights: &[f64; 10]) -> f64 {
        let mut filtered = average(&mut self.post, delta, weights);
        for bass in &mut self.bass {
            filtered = console::channel::highpass(filtered, bass, amount);
        }
        filtered
    }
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
        let [drive, amount, trim] = params.map(f64::from);
        let gain = drive * 2.0;
        let trim = trim * 2.0;
        let width = (amount + 1.0) * (amount + 1.0);
        let cutoff = width * 0.00052 / math::scale(rate);
        let pre = vinyl::weights(width);
        let post = vinyl::weights(width * 2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l * gain, *r * gain);
            let output = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let body = channel.saturate(input[i], width, &pre);
                let removed = channel.highpass(input[i] - body, cutoff, &post);
                (input[i] - removed) * trim
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
