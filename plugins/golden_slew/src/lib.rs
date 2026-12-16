//! GoldenSlew · Airwindows (MIT)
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
    history: [[f64; 2]; 10],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let limits = slew::thresholds(params[0], rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            for (last, threshold) in self.history.iter_mut().zip(limits) {
                frame = std::array::from_fn(|i| {
                    slew::limit(frame[i], last[i], frame[i] - last[i], threshold)
                });
                *last = frame;
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
