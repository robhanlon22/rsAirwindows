//! PurestSaturation · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::purest, noise};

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
}

fn saturate(sample: f64) -> f64 {
    purest::series(
        sample.clamp(-2.032610446872596, 2.032610446872596),
        [
            -0.125,
            0.0078125,
            -0.000244140625,
            3.814697265625e-06,
            -2.9802322387695312e-08,
        ],
    )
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
        let [drive, trim] = params.map(f64::from);
        let drive = drive * 10.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| saturate(x * drive) * trim);
            [*l, *r] = self.noise.dither_both(output, precision);
        }
    }
}
