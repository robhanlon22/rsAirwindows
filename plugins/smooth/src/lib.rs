//! Smooth · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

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
struct Stage {
    previous: f64,
    gain: f64,
}

impl Default for Stage {
    fn default() -> Self {
        Self {
            previous: 0.0,
            gain: 1.0,
        }
    }
}

impl Stage {
    fn process(&mut self, x: f64, ratio: f64, chase: f64) -> f64 {
        let slew = (x - std::mem::replace(&mut self.previous, x)).abs();
        let target = 1.0 - (slew * ratio).sin();
        self.gain = (self.gain * (1.0 - chase) + target * chase).clamp(0.0, 1.0);
        x * self.gain
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [[Stage; 5]; 2],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [smooth, output, wet] = params.map(f64::from);
        let amount = smooth.powf(2.0);
        let makeup = (1.0 + amount * 1.6) * output;
        let ratio = amount * 24.0;
        let chase = amount / math::scale(rate) * 0.083;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| {
                let mut x = dry[ch];
                for stage in &mut self.channels[ch] {
                    x = stage.process(x, ratio, chase);
                }
                x * makeup
            });
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
