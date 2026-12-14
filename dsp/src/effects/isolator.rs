//! Isolator · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Isolator",
    "rsisol",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("High", 0.0),
        Parameter::new("Low", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    biquad_c: [f64; 15],
    noise: crate::noise::Stereo,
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
        let &[control_freq, control_high, control_low] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut bypass: bool = f64::from(control_freq) == 1.0;
        let high = f64::from(control_high);
        let low = f64::from(control_low);
        if high > 0.0 {
            bypass = false;
        }
        if low < 1.0 {
            bypass = false;
        }
        self.biquad_a[0] =
            f64::powf(f64::from(control_freq), 2.0 * f64::sqrt(overallscale)) * 0.4999;
        if self.biquad_a[0] < 0.001 {
            self.biquad_a[0] = 0.001;
        }
        self.biquad_c[0] = {
            self.biquad_b[0] = self.biquad_a[0];
            self.biquad_b[0]
        };
        self.biquad_a[1] = 0.5;
        self.biquad_b[1] = 0.6180339887498949;
        self.biquad_c[1] = 1.618033988749895;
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
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = *left_sample;
            let dry_sample_r: f64 = *right_sample;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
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
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            if bypass {
                input_sample_l = dry_sample_l;
                input_sample_r = dry_sample_r;
            } else {
                input_sample_l = input_sample_l * low + (dry_sample_l - input_sample_l) * high;
                input_sample_r = input_sample_r * low + (dry_sample_r - input_sample_r) * high;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
