//! Sweeten · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, console::Average, math, noise};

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
    pre: [Average; 4],
    post: [Average; 4],
}

fn smooth(stages: &mut [Average], frame: [f64; 2]) -> [f64; 2] {
    stages
        .iter_mut()
        .fold(frame, |frame, stage| stage.push(frame))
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
        let stages = (math::scale(rate) as usize).clamp(1, 4);
        let attenuation = 10.0 - (f64::from(params[0]) * 10.0).floor();
        let amount = 2_f64.powf(-attenuation);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let filtered = smooth(&mut self.pre[..stages], input);
            // A large square can otherwise be replayed by every postfilter.
            let harmonic = filtered.map(|x| clip::soft_limit(x * x * amount, 8.0));
            let correction = smooth(&mut self.post[..stages], harmonic);
            let output = std::array::from_fn(|i| input[i] - correction[i]);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
