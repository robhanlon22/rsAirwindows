//! Density3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Density3",
    "rsden3",
    &[
        Parameter::new("Density", 0.0).linear(-1.0, 4.0),
        Parameter::new("Highpas", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_sample_l: f64,
    iir_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_density, control_highpas, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let density = f64::from(control_density) * 5.0;
        let iir_amount = f64::powf(f64::from(control_highpas), 3.0) / overallscale;
        if iir_amount == 0.0 {
            self.iir_sample_l = 0.0;
            self.iir_sample_r = 0.0;
        }
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.iir_sample_l =
                self.iir_sample_l * (1.0 - iir_amount) + input_sample_l * iir_amount;
            input_sample_l -= self.iir_sample_l;
            self.iir_sample_r =
                self.iir_sample_r * (1.0 - iir_amount) + input_sample_r * iir_amount;
            input_sample_r -= self.iir_sample_r;
            let mut altered: f64 = input_sample_l;
            if density > 1.0 {
                altered = (input_sample_l * density * std::f64::consts::FRAC_PI_2)
                    .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                let x: f64 = altered * altered;
                let mut temp: f64 = altered * x;
                altered -= temp / 6.0;
                temp *= x;
                altered += temp / 120.0;
                temp *= x;
                altered -= temp / 5040.0;
                temp *= x;
                altered += temp / 362880.0;
                temp *= x;
                altered -= temp / 39916800.0;
            }
            if density < 1.0 {
                altered = input_sample_l.clamp(-1.0, 1.0);
                let polarity: f64 = altered;
                let x: f64 = input_sample_l * altered;
                let mut temp: f64 = x;
                altered = temp / 2.0;
                temp *= x;
                altered -= temp / 24.0;
                temp *= x;
                altered += temp / 720.0;
                temp *= x;
                altered -= temp / 40320.0;
                temp *= x;
                altered += temp / 3628800.0;
                altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
            }
            if density > 2.0 {
                input_sample_l = altered;
            } else {
                input_sample_l = input_sample_l * (1.0 - f64::abs(density - 1.0))
                    + altered * f64::abs(density - 1.0);
            }
            altered = input_sample_r;
            if density > 1.0 {
                altered = (input_sample_r * density * std::f64::consts::FRAC_PI_2)
                    .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                let x: f64 = altered * altered;
                let mut temp: f64 = altered * x;
                altered -= temp / 6.0;
                temp *= x;
                altered += temp / 120.0;
                temp *= x;
                altered -= temp / 5040.0;
                temp *= x;
                altered += temp / 362880.0;
                temp *= x;
                altered -= temp / 39916800.0;
            }
            if density < 1.0 {
                altered = input_sample_r.clamp(-1.0, 1.0);
                let polarity: f64 = altered;
                let x: f64 = input_sample_r * altered;
                let mut temp: f64 = x;
                altered = temp / 2.0;
                temp *= x;
                altered -= temp / 24.0;
                temp *= x;
                altered += temp / 720.0;
                temp *= x;
                altered -= temp / 40320.0;
                temp *= x;
                altered += temp / 3628800.0;
                altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
            }
            if density > 2.0 {
                input_sample_r = altered;
            } else {
                input_sample_r = input_sample_r * (1.0 - f64::abs(density - 1.0))
                    + altered * f64::abs(density - 1.0);
            }
            input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * output * wet;
            input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * output * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
