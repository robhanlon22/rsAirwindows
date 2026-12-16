//! NodeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, delay::History, math, noise, quantize};
use metadata::MODES;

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

// Maximum Node at 192 kHz reaches 435 samples back.
const HISTORY: usize = 512;

#[derive(Debug, Default)]
struct State {
    draws: History<[f64; 2], HISTORY>,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.draws.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[node, phase] = params;
        let offset =
            ((f64::from(node * 100.0) * math::scale(sample_rate)) as usize).clamp(1, HISTORY - 1);
        let in_phase = MODES.index(phase) == 1;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let draws =
                [self.noise.left, self.noise.right].map(|seed| f64::from(seed) / noise::UINT_MAX);
            self.draws.push(draws);
            let delayed = self.draws.at(offset);
            [*l, *r] =
                std::array::from_fn(|ch| quantize(input[ch], draws[ch], delayed[ch], in_phase));
            self.noise.advance();
        }
    }
}

fn quantize(input: f64, draw: f64, delayed: f64, in_phase: bool) -> f64 {
    use quantize::HD;
    let scaled = input * HD + draw;
    let dithered = if in_phase {
        scaled - 1.0 + delayed
    } else {
        scaled - delayed
    };
    dithered.floor() / HD
}
