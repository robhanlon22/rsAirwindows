//! Pockey · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, de_rez, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pockey",
    "rspock",
    &[
        Parameter::new("DeFreq", 0.0),
        Parameter::new("DeRez", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    last_sample_l: f64,
    held_sample_l: f64,
    last_soften_l: f64,
    position_l: f64,
    last_sample_r: f64,
    held_sample_r: f64,
    last_soften_r: f64,
    position_r: f64,
    freq_a: f64,
    freq_b: f64,
    rez_a: f64,
    rez_b: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last_sample_l: 0.0,
            held_sample_l: 0.0,
            last_soften_l: 0.0,
            position_l: 0.0,
            last_sample_r: 0.0,
            held_sample_r: 0.0,
            last_soften_r: 0.0,
            position_r: 0.0,
            freq_a: 0.5,
            freq_b: 0.5,
            rez_a: 0.5,
            rez_b: 0.5,
            noise: noise::Stereo::default(),
        }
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
        let &[control_de_freq, control_de_rez, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let freq_min: f64 = 0.08 / overallscale;
        self.freq_a = self.freq_b;
        self.freq_b = f64::powf(1.0 - f64::from(control_de_freq), 3.0)
            * (0.6180339887498949 - freq_min)
            + freq_min;
        self.rez_a = self.rez_b;
        self.rez_b = f64::powf(f64::from(control_de_rez) * 0.6180339887498949, 3.0) + MIN_STEP;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let freq: f64 = ramp.between(self.freq_a, self.freq_b);
            let rez: f64 = ramp.between(self.rez_a, self.rez_b);
            input_sample_l = quantize_mu_law(input_sample_l, rez);
            input_sample_r = quantize_mu_law(input_sample_r, rez);
            self.position_l += freq;
            let mut output_sample: f64 = self.held_sample_l;
            if self.position_l > 1.0 {
                self.position_l -= 1.0;
                self.held_sample_l =
                    self.last_sample_l * self.position_l + input_sample_l * (1.0 - self.position_l);
                output_sample =
                    self.held_sample_l * (1.0 - self.position_l) + output_sample * self.position_l;
            }
            input_sample_l = output_sample;
            let mut slew = f64::abs(input_sample_l - self.last_soften_l) * freq;
            if slew > 0.5 {
                slew = 0.5;
            }
            input_sample_l = input_sample_l * slew + self.last_soften_l * (1.0 - slew);
            self.last_sample_l = dry_sample_l;
            self.last_soften_l = output_sample;
            self.position_r += freq;
            output_sample = self.held_sample_r;
            if self.position_r > 1.0 {
                self.position_r -= 1.0;
                self.held_sample_r =
                    self.last_sample_r * self.position_r + input_sample_r * (1.0 - self.position_r);
                output_sample =
                    self.held_sample_r * (1.0 - self.position_r) + output_sample * self.position_r;
            }
            input_sample_r = output_sample;
            slew = f64::abs(input_sample_r - self.last_soften_r) * freq;
            if slew > 0.5 {
                slew = 0.5;
            }
            input_sample_r = input_sample_r * slew + self.last_soften_r * (1.0 - slew);
            self.last_sample_r = dry_sample_r;
            self.last_soften_r = output_sample;
            let mixed = math::mix(
                [dry_sample_l, dry_sample_r],
                [input_sample_l, input_sample_r],
                wet,
            );
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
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
