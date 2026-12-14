//! ZOutputStage · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZOutputStage",
    "rszout",
    &[Parameter::new("Input", 0.1), Parameter::new("Output", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    biquad_e: [f64; 15],
    biquad_f: [f64; 15],
    iir_sample_al: f64,
    iir_sample_ar: f64,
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
        let &[control_input, control_output] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut in_trim = f64::from(control_input) * 10.0;
        in_trim *= in_trim;
        in_trim *= in_trim;
        let out_pad = f64::from(control_output);
        let iir_amount_a: f64 = 0.00069 / overallscale;
        self.biquad_f[0] = {
            self.biquad_e[0] = 15500.0 / sample_rate;
            self.biquad_e[0]
        };
        self.biquad_f[1] = {
            self.biquad_e[1] = 0.935;
            self.biquad_e[1]
        };
        let k = f64::tan(std::f64::consts::PI * self.biquad_e[0]);
        let norm: f64 = 1.0 / (1.0 + k / self.biquad_e[1] + k * k);
        self.biquad_e[2] = k * k * norm;
        self.biquad_e[3] = 2.0 * self.biquad_e[2];
        self.biquad_e[4] = self.biquad_e[2];
        self.biquad_e[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_e[6] = (1.0 - k / self.biquad_e[1] + k * k) * norm;
        for x in 0i32..7 {
            self.biquad_f[x as usize] = self.biquad_e[x as usize];
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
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
            let mut out_sample: f64 = self.biquad_e[2] * input_sample_l
                + self.biquad_e[3] * self.biquad_e[7]
                + self.biquad_e[4] * self.biquad_e[8]
                - self.biquad_e[5] * self.biquad_e[9]
                - self.biquad_e[6] * self.biquad_e[10];
            self.biquad_e[8] = self.biquad_e[7];
            self.biquad_e[7] = input_sample_l;
            input_sample_l = out_sample;
            self.biquad_e[10] = self.biquad_e[9];
            self.biquad_e[9] = input_sample_l;
            out_sample = self.biquad_e[2] * input_sample_r
                + self.biquad_e[3] * self.biquad_e[11]
                + self.biquad_e[4] * self.biquad_e[12]
                - self.biquad_e[5] * self.biquad_e[13]
                - self.biquad_e[6] * self.biquad_e[14];
            self.biquad_e[12] = self.biquad_e[11];
            self.biquad_e[11] = input_sample_r;
            input_sample_r = out_sample;
            self.biquad_e[14] = self.biquad_e[13];
            self.biquad_e[13] = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l -= input_sample_l
                * input_sample_l
                * input_sample_l
                * input_sample_l
                * input_sample_l
                * 0.1768;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r -= input_sample_r
                * input_sample_r
                * input_sample_r
                * input_sample_r
                * input_sample_r
                * 0.1768;
            out_sample = self.biquad_f[2] * input_sample_l
                + self.biquad_f[3] * self.biquad_f[7]
                + self.biquad_f[4] * self.biquad_f[8]
                - self.biquad_f[5] * self.biquad_f[9]
                - self.biquad_f[6] * self.biquad_f[10];
            self.biquad_f[8] = self.biquad_f[7];
            self.biquad_f[7] = input_sample_l;
            input_sample_l = out_sample;
            self.biquad_f[10] = self.biquad_f[9];
            self.biquad_f[9] = input_sample_l;
            out_sample = self.biquad_f[2] * input_sample_r
                + self.biquad_f[3] * self.biquad_f[11]
                + self.biquad_f[4] * self.biquad_f[12]
                - self.biquad_f[5] * self.biquad_f[13]
                - self.biquad_f[6] * self.biquad_f[14];
            self.biquad_f[12] = self.biquad_f[11];
            self.biquad_f[11] = input_sample_r;
            input_sample_r = out_sample;
            self.biquad_f[14] = self.biquad_f[13];
            self.biquad_f[13] = input_sample_r;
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
