//! Mackity · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mackity",
    "rsmkty",
    &[
        Parameter::new("In Trim", 0.1),
        Parameter::new("Out Pad", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_in_trim, control_out_pad] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut in_trim = f64::from(control_in_trim) * 10.0;
        let out_pad = f64::from(control_out_pad);
        in_trim *= in_trim;
        let iir_amount_a: f64 = 0.001860867 / overallscale;
        let iir_amount_b: f64 = 0.000287496 / overallscale;
        self.biquad_b[0] = {
            self.biquad_a[0] = 19160.0 / sample_rate;
            self.biquad_a[0]
        };
        self.biquad_a[1] = 0.431684981684982;
        self.biquad_b[1] = 1.1582298;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k * k * norm;
        self.biquad_a[3] = 2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_b[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k * k * norm;
        self.biquad_b[3] = 2.0 * self.biquad_b[2];
        self.biquad_b[4] = self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if f64::abs(self.iir_sample_al) < 1.18e-37 {
                self.iir_sample_al = 0.0;
            }
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - iir_amount_a) + input_sample_l * iir_amount_a;
            input_sample_l -= self.iir_sample_al;
            if f64::abs(self.iir_sample_ar) < 1.18e-37 {
                self.iir_sample_ar = 0.0;
            }
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - iir_amount_a) + input_sample_r * iir_amount_a;
            input_sample_r -= self.iir_sample_ar;
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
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
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l -= f64::powf(input_sample_l, 5.0) * 0.1768;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r -= f64::powf(input_sample_r, 5.0) * 0.1768;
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
            if f64::abs(self.iir_sample_bl) < 1.18e-37 {
                self.iir_sample_bl = 0.0;
            }
            self.iir_sample_bl =
                self.iir_sample_bl * (1.0 - iir_amount_b) + input_sample_l * iir_amount_b;
            input_sample_l -= self.iir_sample_bl;
            if f64::abs(self.iir_sample_br) < 1.18e-37 {
                self.iir_sample_br = 0.0;
            }
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - iir_amount_b) + input_sample_r * iir_amount_b;
            input_sample_r -= self.iir_sample_br;
            if out_pad != 1.0 {
                input_sample_l *= out_pad;
                input_sample_r *= out_pad;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
