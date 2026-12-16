//! Console5Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, console, noise};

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
    delta: [console::Difference; 2],
    gain: console::Chase,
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
        let servo = console::Servo::new(rate);
        self.gain.set(f64::from(params[0]));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let output = std::array::from_fn(|i| {
                clip::sine(self.delta[i].corrected(
                    input[i] * gain,
                    &servo,
                    console::curve::arcsine,
                ))
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
