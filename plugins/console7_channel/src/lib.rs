//! Console7Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console, noise};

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
    gain: console::Chase<64>,
    pre: console::Lowpass,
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
        self.gain
            .set_fader(f64::from(params[0]) * 1.272019649514069, left.len());
        self.pre.tune(20000.0 / rate, 1.618033988749895);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let drive = gain.powf(3.0);
            let output = self.pre.filter(input).map(|x| {
                let shaped = console::curve::seven_channel(x * drive);
                if gain == 0.0 { shaped } else { shaped / gain }
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
