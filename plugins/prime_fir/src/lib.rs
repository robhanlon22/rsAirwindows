//! PrimeFIR · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math, noise,
    sinc::{Filter, PRIME, Spacing},
};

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

#[derive(Debug)]
struct State {
    filter: Filter,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            filter: Filter::new(&PRIME),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.filter.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[freq, width, spacing] = params;
        let scale = math::scale(sample_rate);
        let length = (f64::from(width) * 256.0 * scale) as usize;
        let (mode, trim) = if spacing >= 0.5 {
            (Spacing::Sparse, 0.5)
        } else {
            (Spacing::Uniform, 0.25)
        };
        let mut response = self.filter.tune(length, freq, scale, mode);
        let gain = response.frequency().sqrt();
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (sum, _) = response.process(dry);
            let frame = sum.map(|x| x * trim * gain);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
