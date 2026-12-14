//! Ultrasonic · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Ultrasonic", "rsultr", &[]);

#[derive(Debug, Default)]
struct State {
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    biquad_c: [f64; 15],
    biquad_d: [f64; 15],
    biquad_e: [f64; 15],
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.biquad_e[0] = {
            self.biquad_d[0] = {
                self.biquad_c[0] = {
                    self.biquad_b[0] = {
                        self.biquad_a[0] = 20000.0 / sample_rate;
                        self.biquad_a[0]
                    };
                    self.biquad_b[0]
                };
                self.biquad_c[0]
            };
            self.biquad_d[0]
        };
        self.biquad_a[1] = 0.50623256;
        self.biquad_b[1] = 0.56116312;
        self.biquad_c[1] = 0.70710678;
        self.biquad_d[1] = 1.10134463;
        self.biquad_e[1] = 3.19622661;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k * k * norm;
        self.biquad_a[3] = 2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k * k * norm;
        self.biquad_b[3] = 2.0 * self.biquad_b[2];
        self.biquad_b[4] = self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_c[0]);
        norm = 1.0 / (1.0 + k / self.biquad_c[1] + k * k);
        self.biquad_c[2] = k * k * norm;
        self.biquad_c[3] = 2.0 * self.biquad_c[2];
        self.biquad_c[4] = self.biquad_c[2];
        self.biquad_c[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_c[6] = (1.0 - k / self.biquad_c[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_d[0]);
        norm = 1.0 / (1.0 + k / self.biquad_d[1] + k * k);
        self.biquad_d[2] = k * k * norm;
        self.biquad_d[3] = 2.0 * self.biquad_d[2];
        self.biquad_d[4] = self.biquad_d[2];
        self.biquad_d[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_d[6] = (1.0 - k / self.biquad_d[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_e[0]);
        norm = 1.0 / (1.0 + k / self.biquad_e[1] + k * k);
        self.biquad_e[2] = k * k * norm;
        self.biquad_e[3] = 2.0 * self.biquad_e[2];
        self.biquad_e[4] = self.biquad_e[2];
        self.biquad_e[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_e[6] = (1.0 - k / self.biquad_e[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut out_sample_l: f64 = self.biquad_a[2] * input_sample_l
                + self.biquad_a[3] * self.biquad_a[7]
                + self.biquad_a[4] * self.biquad_a[8]
                - self.biquad_a[5] * self.biquad_a[9]
                - self.biquad_a[6] * self.biquad_a[10];
            self.biquad_a[8] = self.biquad_a[7];
            self.biquad_a[7] = input_sample_l;
            input_sample_l = out_sample_l;
            self.biquad_a[10] = self.biquad_a[9];
            self.biquad_a[9] = input_sample_l;
            out_sample_l = self.biquad_b[2] * input_sample_l
                + self.biquad_b[3] * self.biquad_b[7]
                + self.biquad_b[4] * self.biquad_b[8]
                - self.biquad_b[5] * self.biquad_b[9]
                - self.biquad_b[6] * self.biquad_b[10];
            self.biquad_b[8] = self.biquad_b[7];
            self.biquad_b[7] = input_sample_l;
            input_sample_l = out_sample_l;
            self.biquad_b[10] = self.biquad_b[9];
            self.biquad_b[9] = input_sample_l;
            out_sample_l = self.biquad_c[2] * input_sample_l
                + self.biquad_c[3] * self.biquad_c[7]
                + self.biquad_c[4] * self.biquad_c[8]
                - self.biquad_c[5] * self.biquad_c[9]
                - self.biquad_c[6] * self.biquad_c[10];
            self.biquad_c[8] = self.biquad_c[7];
            self.biquad_c[7] = input_sample_l;
            input_sample_l = out_sample_l;
            self.biquad_c[10] = self.biquad_c[9];
            self.biquad_c[9] = input_sample_l;
            out_sample_l = self.biquad_d[2] * input_sample_l
                + self.biquad_d[3] * self.biquad_d[7]
                + self.biquad_d[4] * self.biquad_d[8]
                - self.biquad_d[5] * self.biquad_d[9]
                - self.biquad_d[6] * self.biquad_d[10];
            self.biquad_d[8] = self.biquad_d[7];
            self.biquad_d[7] = input_sample_l;
            input_sample_l = out_sample_l;
            self.biquad_d[10] = self.biquad_d[9];
            self.biquad_d[9] = input_sample_l;
            out_sample_l = self.biquad_e[2] * input_sample_l
                + self.biquad_e[3] * self.biquad_e[7]
                + self.biquad_e[4] * self.biquad_e[8]
                - self.biquad_e[5] * self.biquad_e[9]
                - self.biquad_e[6] * self.biquad_e[10];
            self.biquad_e[8] = self.biquad_e[7];
            self.biquad_e[7] = input_sample_l;
            input_sample_l = out_sample_l;
            self.biquad_e[10] = self.biquad_e[9];
            self.biquad_e[9] = input_sample_l;
            let mut out_sample_r: f64 = self.biquad_a[2] * input_sample_r
                + self.biquad_a[3] * self.biquad_a[11]
                + self.biquad_a[4] * self.biquad_a[12]
                - self.biquad_a[5] * self.biquad_a[13]
                - self.biquad_a[6] * self.biquad_a[14];
            self.biquad_a[12] = self.biquad_a[11];
            self.biquad_a[11] = input_sample_r;
            input_sample_r = out_sample_r;
            self.biquad_a[14] = self.biquad_a[13];
            self.biquad_a[13] = input_sample_r;
            out_sample_r = self.biquad_b[2] * input_sample_r
                + self.biquad_b[3] * self.biquad_b[11]
                + self.biquad_b[4] * self.biquad_b[12]
                - self.biquad_b[5] * self.biquad_b[13]
                - self.biquad_b[6] * self.biquad_b[14];
            self.biquad_b[12] = self.biquad_b[11];
            self.biquad_b[11] = input_sample_r;
            input_sample_r = out_sample_r;
            self.biquad_b[14] = self.biquad_b[13];
            self.biquad_b[13] = input_sample_r;
            out_sample_r = self.biquad_c[2] * input_sample_r
                + self.biquad_c[3] * self.biquad_c[11]
                + self.biquad_c[4] * self.biquad_c[12]
                - self.biquad_c[5] * self.biquad_c[13]
                - self.biquad_c[6] * self.biquad_c[14];
            self.biquad_c[12] = self.biquad_c[11];
            self.biquad_c[11] = input_sample_r;
            input_sample_r = out_sample_r;
            self.biquad_c[14] = self.biquad_c[13];
            self.biquad_c[13] = input_sample_r;
            out_sample_r = self.biquad_d[2] * input_sample_r
                + self.biquad_d[3] * self.biquad_d[11]
                + self.biquad_d[4] * self.biquad_d[12]
                - self.biquad_d[5] * self.biquad_d[13]
                - self.biquad_d[6] * self.biquad_d[14];
            self.biquad_d[12] = self.biquad_d[11];
            self.biquad_d[11] = input_sample_r;
            input_sample_r = out_sample_r;
            self.biquad_d[14] = self.biquad_d[13];
            self.biquad_d[13] = input_sample_r;
            out_sample_r = self.biquad_e[2] * input_sample_r
                + self.biquad_e[3] * self.biquad_e[11]
                + self.biquad_e[4] * self.biquad_e[12]
                - self.biquad_e[5] * self.biquad_e[13]
                - self.biquad_e[6] * self.biquad_e[14];
            self.biquad_e[12] = self.biquad_e[11];
            self.biquad_e[11] = input_sample_r;
            input_sample_r = out_sample_r;
            self.biquad_e[14] = self.biquad_e[13];
            self.biquad_e[13] = input_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
