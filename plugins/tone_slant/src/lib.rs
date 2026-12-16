//! ToneSlant · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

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

struct State {
    history: [[f64; 2]; 102],
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            history: [[0.0; 2]; 102],
            noise: Default::default(),
        }
    }
}

struct Slope {
    weights: [f64; 100],
    length: usize,
    shift: usize,
}

impl Slope {
    fn new(width: f64) -> Self {
        let mut weights = [0.0; 100];
        let length = width.ceil() as usize;
        weights[0] = 1.0 / width;
        for (i, weight) in weights[..length].iter_mut().enumerate().skip(1) {
            *weight = (1.0 - i as f64 / width) / width;
        }
        Self {
            weights,
            length,
            shift: width as usize + 1,
        }
    }

    fn average(&self, input: [f64; 2], history: &mut [[f64; 2]]) -> [f64; 2] {
        history.copy_within(..self.shift, 1);
        history[0] = input;
        let mut sum = input.map(|x| x * self.weights[0]);
        for (frame, &weight) in history.iter().zip(&self.weights[..self.length]).skip(1) {
            for i in 0..2 {
                sum[i] += frame[i] * weight;
            }
        }
        sum
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [voicing, highs] = params.map(f64::from);
        let slope = Slope::new(voicing * 99.0 + 1.0);
        let amount = highs * 2.0 - 1.0;
        // A shorter window must not leave stale history for the next sweep.
        self.history[slope.shift..].fill([0.0; 2]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let average = slope.average(input, &mut self.history);
            let frame = std::array::from_fn(|i| input[i] + (input[i] - average[i] * 2.0) * amount);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
