//! Silken · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math, noise,
    sinc::{Filter, Spacing, UNPRIME},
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
    previous: [f64; 2],
}

impl Default for State {
    fn default() -> Self {
        Self {
            filter: Filter::new(&UNPRIME),
            noise: noise::Stereo::default(),
            previous: [0.0; 2],
        }
    }
}

fn soften(previous: &mut f64, input: f64) -> f64 {
    let speed = 1.0 / input.abs().max(1.0);
    let next = input.sin() * 0.9549925859 * speed + *previous * (1.0 - speed);
    // The original descending copy carries the newest value all the way
    // to slot zero each sample. Only the preceding frame is audible.
    std::mem::replace(previous, next)
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.filter.reset();
        self.noise = noise::Stereo::default();
        self.previous = [0.0; 2];
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[silken, control, window] = params;
        let wet = f64::from(silken);
        let scale = math::scale(sample_rate);
        let length = (f64::from(window * window) * 256.0 * scale + 2.0) as usize;
        let mut response = self.filter.tune(length, control, scale, Spacing::Sparse);
        let gain = (response.frequency() * 0.6180339887498949).sqrt();
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (sum, aligned) = response.process(dry);
            let frame = std::array::from_fn(|i| {
                aligned[i] * (wet + 1.0) - soften(&mut self.previous[i], sum[i] * gain) * wet
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
