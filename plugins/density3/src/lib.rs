//! Density3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, ramp};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,4,0b1101>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bass: [f64; 2],
    cutoff: ramp::Control,
}

// Preserve the original series and evaluation order in both directions.
fn overdrive(sample: f64, density: f64) -> f64 {
    use std::f64::consts::FRAC_PI_2;
    let mut shaped = (sample * density * FRAC_PI_2).clamp(-FRAC_PI_2, FRAC_PI_2);
    let square = shaped * shaped;
    let mut power = shaped * square;
    shaped -= power / 6.0;
    power *= square;
    shaped += power / 120.0;
    power *= square;
    shaped -= power / 5040.0;
    power *= square;
    shaped += power / 362880.0;
    power *= square;
    shaped - power / 39916800.0
}

fn inverse_saturation(sample: f64) -> f64 {
    // Above unity the original uses |sample| as the squared argument.
    // Stop at the first maximum of 1 - cos(x). The polynomial alone
    // would eventually amplify the input to the fifth power.
    use std::f64::consts::PI;
    let square = (sample * sample.clamp(-1.0, 1.0)).min(PI * PI);
    let mut power = square;
    let mut shaped = power / 2.0;
    power *= square;
    shaped -= power / 24.0;
    power *= square;
    shaped += power / 720.0;
    power *= square;
    shaped -= power / 40320.0;
    power *= square;
    shaped += power / 3628800.0;
    if sample < 0.0 { -shaped } else { shaped }
}

fn saturate(sample: f64, density: f64) -> f64 {
    let shaped = if density > 1.0 {
        overdrive(sample, density)
    } else if density < 1.0 {
        inverse_saturation(sample)
    } else {
        return sample;
    };
    if density > 2.0 {
        return shaped;
    }
    let blend = (density - 1.0).abs();
    sample * (1.0 - blend) + shaped * blend
}

// Reciprocal squared high-pass magnitude is affine in cot²(w/2).
// Preserve its low-frequency slope and gain at 11.025 kHz.
fn fitted_highpass(amount: f64, scale: f64, correction: f64) -> (f64, f64) {
    if scale == 1. || amount == 1. {
        return (amount, 1.);
    }
    let k = amount / (2. - amount);
    let d = (1. + k * k * correction).sqrt();
    let cutoff = k * scale;
    (2. * cutoff / (d + cutoff), (1. - k) / (d - cutoff))
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, cutoff, trim, wet] = params.map(f64::from);
        let amount = cutoff.powf(3.0);
        let density = drive * 5.0;
        let scale = 44_100. / rate;
        let z = scale / (std::f64::consts::FRAC_PI_4 * scale).tan();
        let correction = 1. - z * z;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            // A zero target follows the same coefficient ramp as its nearest
            // neighbour. Let the low-pass release its own stored charge.
            let amount = self.cutoff.at_rate(amount, rate);
            let (new_amount, gain) = fitted_highpass(amount, scale, correction);
            let frame: [f64; 2] = std::array::from_fn(|i| {
                let low = if amount < math::NEAR_DC {
                    math::Lowpass::new(amount, rate).process(&mut self.bass[i], input[i])
                } else {
                    self.bass[i] = self.bass[i] * (1. - new_amount) + input[i] * new_amount;
                    self.bass[i]
                };
                (input[i] - low) * gain
            });
            let processed: [f64; 2] = frame.map(|x| saturate(x, density) * trim);
            let output = std::array::from_fn(|i| input[i] * (1.0 - wet) + processed[i] * wet);
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
