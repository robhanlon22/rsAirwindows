//! ChromeOxide · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, console, math, noise};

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
    channels: [Channel; 2],
    bank: usize,
}

#[derive(Default)]
struct Channel {
    high: [f64; 2],
    low: [f64; 2],
    history: [f64; 5],
}

impl Channel {
    fn split(&mut self, x: f64, bank: usize, amount: f64, glitch: f64) -> (f64, f64) {
        let high = console::channel::highpass(x, &mut self.high[bank], amount);
        // The multiplier is squared. Leave up to 2x correction alone
        // and keep it below 8x before it reaches the bass filter.
        let factor = clip::soft_limit(high.abs() * glitch, std::f64::consts::SQRT_2);
        let bass = x - high * factor * factor;
        self.low[bank] = self.low[bank] * (1.0 - amount) + bass * amount;
        (self.low[bank], high)
    }

    fn interpolate(&mut self, x: f64, position: f64) -> f64 {
        self.history.rotate_right(1);
        self.history[0] = x;
        if position >= 4.0 {
            return x;
        }
        let i = position as usize;
        self.history[i] * (position - i as f64) + self.history[i + 1] * ((i + 1) as f64 - position)
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [amount, bias] = params.map(f64::from);
        let scale = math::scale(rate);
        let bias = bias / 1.31578947368421;
        let intensity = 0.9 + amount.powf(2.0);
        let cutoff = (1.0 - intensity / (10.0 + bias * 4.0)).powf(2.0) / scale;
        let density = intensity * 80.0 + 1.0;
        let spread = intensity / (1.0 + bias) * scale;
        let bias = bias * scale;
        let glitch = (intensity - 1.0).max(0.0);
        let gain = (intensity * intensity).max(1.0);
        let bass_trim = 1.0 / gain;
        let high_trim = ((intensity + 1.0) / 2.0).max(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = self.bank;
            self.bank ^= 1;
            let seeds = [self.noise.left, self.noise.right];
            let output = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let (bass, high) = channel.split(input[i] * gain, bank, cutoff, glitch);
                let position = bias + f64::from(seeds[i]) / noise::UINT_MAX * spread;
                let delayed = channel.interpolate(high, position);
                clip::sine(delayed * density) / density * high_trim + bass * bass_trim
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
