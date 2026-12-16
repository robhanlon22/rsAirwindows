//! Pockey · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, de_rez, math, noise, ramp};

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
    controls: ramp::Targets<2>,
    position: f64,
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Channel {
    last_input: f64,
    held: f64,
    previous: f64,
}

impl Channel {
    fn process(
        &mut self,
        input: f64,
        advance: bool,
        position: f64,
        frequency: f64,
        resolution: f64,
    ) -> f64 {
        let previous_hold = self.held;
        let output = if advance {
            let quantized = quantize_mu_law(input, resolution);
            self.held = self.last_input * position + quantized * (1.0 - position);
            self.held * (1.0 - position) + previous_hold * position
        } else {
            self.held
        };
        let weight = ((output - self.previous).abs() * frequency).min(0.5);
        let softened = output * weight + self.previous * (1.0 - weight);
        self.last_input = input;
        self.previous = output;
        softened
    }
}

const MIN_STEP: f64 = 1.0 / 4096.0;

// Pockey uses log(255) on the way in and base 256 on the way out.
// At the minimum step the encoded peak spans ceil(4096 ln(256)/ln(255)) bins.
fn quantize_mu_law(input: f64, step: f64) -> f64 {
    let compressed = (1.0 + 255.0 * input.abs().min(1.0)).ln() / 255.0_f64.ln();
    // With the default binary step every whole-bin subtraction is exact.
    let rounded = if step == MIN_STEP && compressed >= MIN_STEP {
        (compressed / MIN_STEP).ceil() * MIN_STEP
    } else {
        de_rez::round_away_with_limit::<4099>(compressed, step)
    };
    let level = (rounded * (1.0 - step)).min(1.0);
    ((256.0_f64.powf(level) - 1.0) / 255.0).copysign(input)
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [speed, bits, wet] = params.map(f64::from);
        let floor = 0.08 / math::scale(sample_rate);
        let frequency = (1.0 - speed).powf(3.0) * (0.6180339887498949 - floor) + floor;
        let resolution = (bits * 0.6180339887498949).powf(3.0) + MIN_STEP;
        let controls = self.controls.update([frequency, resolution]);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [frequency, resolution] = controls.at(ramp);
            self.position += frequency;
            let advance = self.position > 1.0;
            if advance {
                self.position -= 1.0;
            }
            let output = std::array::from_fn(|i| {
                self.channels[i].process(input[i], advance, self.position, frequency, resolution)
            });
            [*l, *r] = self.noise.output(math::mix(input, output, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MIN_STEP, quantize_mu_law};

    #[test]
    fn default_and_automated_steps_preserve_mu_law_rounding() {
        // At 0.997 the encoded input requires 4,097 subtractions.
        // Using a remainder at the automated setting would change low bits.
        for step in [MIN_STEP, MIN_STEP + 1e-12] {
            for input in [1e-8_f64, 0.125, 0.5, 0.997, 1.0, 2.0] {
                let encoded = (1.0 + 255.0 * input.min(1.0)).ln() / 255.0_f64.ln();
                let mut residual = encoded;
                while residual > 0.0 {
                    residual -= step;
                }
                let level = ((encoded - residual) * (1.0 - step)).min(1.0);
                let expected = (256.0_f64.powf(level) - 1.0) / 255.0;
                assert_eq!(quantize_mu_law(input, step), expected);
                assert_eq!(quantize_mu_law(-input, step), -expected);
            }
        }
    }
}
