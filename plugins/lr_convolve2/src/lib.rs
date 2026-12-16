//! LRConvolve2 · Airwindows (MIT)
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

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

fn gated_mean([l, r]: [f64; 2], soar: f64) -> f64 {
    let a = l.abs() + soar * soar;
    let b = r.abs() + soar * soar;
    let level = (b / a).sqrt() * a;
    if (l < 0.0) == (r < 0.0) {
        (level - soar).max(0.0)
    } else {
        (-level + soar).min(0.0)
    }
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_soar] = params;
        let soar: f64 = 0.3 - f64::from(control_soar) * 0.3;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = gated_mean(input, soar);
            [*l, *r] = self.noise.output([output; 2], precision);
        }
    }
}
