//! Slew2 · Airwindows (MIT)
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

use airwindows_dsp::slew;

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    history: [f64; 3],
    correction: [f64; 2],
    previous: f64,
}

impl Channel {
    fn halfway(&mut self, input: f64) -> f64 {
        let [a, b, c] = self.history;
        self.history = [input, a, b];
        (input + a + (-b + c) * 0.041421356237309505) / 2.0
    }

    fn antialias(&mut self, phase: usize, difference: f64) -> f64 {
        const DECAY: f64 = 0.915965594177219;
        self.correction[phase] = self.correction[phase] * DECAY + difference;
        self.correction[1 - phase] = self.correction[1 - phase] * DECAY - difference;
        self.correction[phase] * DECAY
    }

    fn process(&mut self, input: f64, threshold: f64) -> f64 {
        // The reference compares the midpoint with its own dry copy.
        // It advances the antialias filter with zero error, then limits
        // only the second half of the step.
        let midpoint = self.halfway(input);
        let half = self.antialias(0, 0.0);
        let limited = slew::limit(input, midpoint, input - midpoint, threshold);
        let full = self.antialias(1, limited - input);
        let output = input + (full + half + self.previous) / 0.734;
        self.previous = full / 2.0;
        output
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let threshold = slew::threshold(params[0], (2.0 / 44100.0) * rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].process(input[i], threshold));
            [*l, *r] = frame;
        }
    }
}
