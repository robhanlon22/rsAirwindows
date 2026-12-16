//! Dirt · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, biquad, console, math, noise};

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
    bass: [f64; 2],
    filters: biquad::DriveBank,
}

// A cutoff jump can put the resonator outside the useful part of the polynomial.
// Bound its input before amplification in the following stage.
fn shape(sample: f64, gain: f64) -> f64 {
    let x = sample.clamp(-2.0, 2.0);
    (x - x * x.abs() * 0.5) * gain
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, lowpass, highpass, pad, wet] = params.map(f64::from);
        let gain = 1.0 - (1.0 - gain).powf(2.0) + 1.0;
        let cutoff = (lowpass * 25000.0 / rate).clamp(0.001, 0.49);
        let amount = if highpass == 0.0 {
            0.0
        } else {
            (highpass.powf(3.0) * 0.5).max(1e-8) / math::scale(rate)
        };
        self.filters.retune(cutoff);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let dry = [*l, *r];
            let frame: [f64; 2] = std::array::from_fn(|i| {
                if self.bass[i].abs() < 1.18e-33 {
                    self.bass[i] = 0.0;
                }
                console::channel::highpass(input[i], &mut self.bass[i], amount).clamp(-1.0, 1.0)
            });
            let frame = self.filters.process(frame, |x| shape(x, gain));
            let output = std::array::from_fn(|i| frame[i] * wet * pad + dry[i] * (1.0 - wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
