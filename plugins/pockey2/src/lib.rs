//! Pockey2 · Airwindows (MIT)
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

fn quantize(input: f64, levels: f64) -> f64 {
    // The original compressor normalizes by ln(255), while the expansion
    // uses base 256. Truncate the magnitude before restoring its sign.
    let compressed = (1.0 + 255.0 * input.abs().min(1.0)).ln() / 255.0_f64.ln();
    let step = (compressed * levels).floor() / levels;
    let expanded = (256.0_f64.powf(step.min(1.0)) - 1.0) / 255.0;
    expanded.copysign(input)
}

#[derive(Debug, Default)]
struct Channel {
    held: f64,
    previous_input: f64,
}

impl Channel {
    fn process(&mut self, input: f64, levels: f64, scale: f64, capture: bool) -> f64 {
        let crushed = quantize(input, levels);
        let change = (crushed - self.previous_input).abs();
        self.previous_input = input;
        let blur = (0.6180339887498949 - change * scale).max(0.0);
        let previous = self.held;
        if capture {
            self.held = crushed;
        }
        self.held * blur + previous * (1.0 - blur)
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    remaining: usize,
    noise: noise::Stereo,
}

impl State {
    fn capture(&mut self, period: usize) -> bool {
        if self.remaining == 0 {
            // Changes to DeFreq take effect at the next capture. Both zero
            // and one sample periods capture every input.
            self.remaining = period.saturating_sub(1);
            true
        } else {
            self.remaining -= 1;
            false
        }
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
        let [frequency, resolution, wet] = params.map(f64::from);
        let scale = math::scale(rate);
        let period = (frequency.powf(3.0) * 32.0 * scale).floor() as usize;
        let levels = 2.0_f64.powf(4.0 + resolution * 12.0).trunc();
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let capture = self.capture(period);
            let processed = std::array::from_fn(|ch| {
                self.channels[ch].process(dry[ch], levels, scale, capture)
            });
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortening_the_period_preserves_the_active_hold() {
        let mut state = State::default();
        assert!(state.capture(3));
        assert!(!state.capture(0));
        assert!(!state.capture(1));
        assert!(state.capture(0));
        assert!(state.capture(1));
    }
}
