//! Coils2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Coils2",
    "rscoim",
    &[
        Parameter::new("Saturate", 0.0),
        Parameter::new("Cheapness", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    hysteresis_l: f64,
    hysteresis_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            biquad_a: [0.0; 15],
            biquad_b: [0.0; 15],
            hysteresis_l: 0.0,
            hysteresis_r: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.hysteresis_l = state.hysteresis_r;
        state
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_saturate, control_cheapness, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut dist_scaling = f64::powf(1.0 - f64::from(control_saturate), 2.0);
        if dist_scaling < 0.0001 {
            dist_scaling = 0.0001;
        }
        self.biquad_a[0] = 600.0 / sample_rate;
        self.biquad_a[1] = 0.01 + f64::powf(f64::from(control_cheapness), 2.0) * 0.5;
        let iir_amount: f64 = self.biquad_a[1] / overallscale;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k / self.biquad_a[1] * norm;
        self.biquad_a[4] = -self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        self.biquad_b[0] = (21890.0 - self.biquad_a[1] * 890.0) / sample_rate;
        self.biquad_b[1] = 0.89;
        k = f64::tan(std::f64::consts::PI * self.biquad_b[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k * k * norm;
        self.biquad_b[3] = 2.0 * self.biquad_b[2];
        self.biquad_b[4] = self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if self.biquad_a[0] < 0.49999 {
                let mut temp_sample: f64 = input_sample_l * self.biquad_a[2] + self.biquad_a[7];
                self.biquad_a[7] = -(temp_sample * self.biquad_a[5]) + self.biquad_a[8];
                self.biquad_a[8] =
                    input_sample_l * self.biquad_a[4] - temp_sample * self.biquad_a[6];
                input_sample_l = temp_sample;
                temp_sample = input_sample_r * self.biquad_a[2] + self.biquad_a[9];
                self.biquad_a[9] = -(temp_sample * self.biquad_a[5]) + self.biquad_a[10];
                self.biquad_a[10] =
                    input_sample_r * self.biquad_a[4] - temp_sample * self.biquad_a[6];
                input_sample_r = temp_sample;
            }
            let mut diff_sample_l: f64 = (dry_sample_l - input_sample_l) / dist_scaling;
            let mut diff_sample_r: f64 = (dry_sample_r - input_sample_r) / dist_scaling;
            if self.biquad_b[0] < 0.49999 {
                let mut temp_sample: f64 = diff_sample_l * self.biquad_b[2] + self.biquad_b[7];
                self.biquad_b[7] = diff_sample_l * self.biquad_b[3]
                    - temp_sample * self.biquad_b[5]
                    + self.biquad_b[8];
                self.biquad_b[8] =
                    diff_sample_l * self.biquad_b[4] - temp_sample * self.biquad_b[6];
                diff_sample_l = temp_sample;
                temp_sample = diff_sample_r * self.biquad_b[2] + self.biquad_b[9];
                self.biquad_b[9] = diff_sample_r * self.biquad_b[3]
                    - temp_sample * self.biquad_b[5]
                    + self.biquad_b[10];
                self.biquad_b[10] =
                    diff_sample_r * self.biquad_b[4] - temp_sample * self.biquad_b[6];
                diff_sample_r = temp_sample;
            }
            self.hysteresis_l = self.hysteresis_l * (1.0 - iir_amount) + diff_sample_l * iir_amount;
            if f64::abs(self.hysteresis_l) < 1.18e-37 {
                self.hysteresis_l = 0.0;
            } else {
                diff_sample_l -= self.hysteresis_l;
            }
            diff_sample_l = diff_sample_l.clamp(-1.571, 1.571);
            self.hysteresis_l = self.hysteresis_l.clamp(-1.571, 1.571);
            self.hysteresis_r = self.hysteresis_r * (1.0 - iir_amount) + diff_sample_r * iir_amount;
            if f64::abs(self.hysteresis_r) < 1.18e-37 {
                self.hysteresis_r = 0.0;
            } else {
                diff_sample_r -= self.hysteresis_r;
            }
            diff_sample_r = diff_sample_r.clamp(-1.571, 1.571);
            self.hysteresis_r = self.hysteresis_r.clamp(-1.571, 1.571);
            input_sample_l +=
                (f64::sin(diff_sample_l) - f64::sin(self.hysteresis_l)) * dist_scaling;
            input_sample_r +=
                (f64::sin(diff_sample_r) - f64::sin(self.hysteresis_r)) * dist_scaling;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
