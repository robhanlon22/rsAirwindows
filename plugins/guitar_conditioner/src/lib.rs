//! GuitarConditioner · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::channel, math, noise};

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
    treble: [Band; 2],
    bass: [Band; 2],
    bank: usize,
}

#[derive(Default)]
struct Band {
    history: [f64; 2],
    previous: f64,
}

impl Band {
    fn process(&mut self, x: f64, bank: usize, offset: f64, amount: f64, threshold: f64) -> f64 {
        let high = channel::highpass(x, &mut self.history[bank], offset.clamp(0.0, 1.0) * amount);
        self.previous = channel::limit(high, self.previous, threshold);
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
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let high = input[i] + input[i];
                let treble_offset = 1.0 - 0.3333333333 + (1.0 - high.abs()) * -0.3333333333;
                let bass_offset = 1.0 - 0.6666666666 + input[i].abs() * 0.6666666666;
                let treble = self.treble[i].process(
                    high,
                    bank,
                    treble_offset,
                    (0.287496 / scale) * 2.0,
                    0.0081 / scale,
                );
                let bass = self.bass[i].process(
                    input[i],
                    bank,
                    bass_offset,
                    (0.085184 / scale) * 2.0,
                    0.0256 / scale,
                );
                treble + bass
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
