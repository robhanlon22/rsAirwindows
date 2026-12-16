//! DubSub2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, biquad, math, noise};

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
    bump: [f64; 2],
    filters: [biquad::Stereo; 2],
    noise: noise::Stereo,
}

impl State {
    fn head_bump(&mut self, input: [f64; 2], drive: f64, decay: f64) -> [f64; 2] {
        for (bump, sample) in self.bump.iter_mut().zip(input) {
            *bump += sample * drive;
            math::cubic_feedback(bump, decay);
        }
        let mut signal = self.bump;
        for filter in &mut self.filters {
            signal = [filter.left(signal[0]), filter.right(signal[1])];
        }
        signal
    }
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
        let &[amount, frequency, wet] = params;
        let scale = math::scale(rate);
        let drive = f64::from(amount) * 0.1 / scale;
        let decay = 0.0618 / scale.sqrt();
        let center = (f64::from(frequency * frequency) * 175.0 + 25.0) / rate;
        for (filter, f) in self.filters.iter_mut().zip([center, center * 0.9375]) {
            filter.tune_bandpass(f, 0.6180339887498949);
        }
        let wet = f64::from(wet);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bump = self.head_bump(input, drive, decay);
            let frame = std::array::from_fn(|i| bump[i] * wet + input[i] * (1.0 - wet));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
