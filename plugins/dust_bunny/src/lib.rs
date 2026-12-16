//! DustBunny · Airwindows (MIT)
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

#[derive(Default)]
struct Channel {
    history: [f32; 3],
    a: f32,
    b: f32,
    previous: f32,
}
impl Channel {
    fn halfway(&mut self, input: f32) -> f32 {
        let [recent, middle, older] = self.history;
        self.history = [input, recent, middle];
        let tweak = (-middle + older) * 0.041_421_358_f32;
        (input + recent + tweak) * 0.5
    }

    fn process(&mut self, input: f32, mask: u32) -> f32 {
        let halfway = self.halfway(input);
        let half = filter(&mut self.b, &mut self.a, dropout(halfway, mask));
        let delta = filter(&mut self.a, &mut self.b, dropout(input, mask));
        let correction = f64::from(delta + half + self.previous);
        self.previous = delta * 0.5;
        (f64::from(input) + correction / 2.5) as f32
    }
}

/// Measure the change caused by dropping a sample. Both phases inspect
/// the float mantissa. The low bits of a widened float are always zero.
fn dropout(sample: f32, mask: u32) -> f32 {
    if sample.to_bits() & mask == 0 {
        -sample
    } else {
        0.0
    }
}

fn filter(active: &mut f32, other: &mut f32, delta: f32) -> f32 {
    const DECAY: f32 = 0.915_965_6;
    *active = *active * DECAY + delta;
    *other = *other * DECAY - delta;
    *active * DECAY
}

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let bits = ((1.255 - f64::from(params[0])).powf(5.0) * 1000.0) as u32;
        let mask = bits.wrapping_mul(bits);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.float_history_input(*l, *r);
            *l = f64::from(self.channels[0].process(a as f32, mask));
            *r = f64::from(self.channels[1].process(b as f32, mask));
        }
    }
}
