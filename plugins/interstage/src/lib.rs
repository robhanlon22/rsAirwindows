//! Interstage · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise, slew};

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

const LIMIT: f64 = 0.381966011250105;

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    bank: usize,
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    filters: [[f64; 3]; 2],
    previous: f64,
}
impl Channel {
    fn filter(&mut self, input: f64, bank: usize, cutoffs: [f64; 3]) -> f64 {
        let mut low = (input + self.previous) * 0.5;
        for (stage, cutoff) in self.filters[bank].iter_mut().zip(cutoffs) {
            *stage = *stage * (1.0 - cutoff) + low * cutoff;
            low = *stage;
        }
        let high = input - low;
        let reference = self.filters[bank][0];
        self.previous = slew::limit(high, reference, high - reference, LIMIT);
        self.previous
    }
}
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let cutoffs = [LIMIT / scale, 0.00295 / scale, 0.00295 / scale];
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|i| self.channels[i].filter(input[i], self.bank, cutoffs));
            self.bank ^= 1;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
