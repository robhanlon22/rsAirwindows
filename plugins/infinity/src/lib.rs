//! Infinity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise, reverb::infinity::Network};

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
    network: Network,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.network.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [filter, damping, size, wet] = params.map(f64::from);
        self.network
            .tune(sample_rate, filter, size.powf(2.0) * 90.0 + 10.0);
        let damping = damping.powf(2.0) * 0.5;
        let damping = [damping, 0.0, 0.0, 0.0, damping, 0.0, 0.0, 0.0];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = self.network.filter(dry).map(|x| x * wet * 0.5);
            // Infinity feeds its first group in reverse allpass order.
            let [a, b, c, d] = self.network.diffuse(input);
            let sends = [d, c, b, a, a, b, c, d];
            let output = self.network.output(sends, dry, 1.0, damping);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
