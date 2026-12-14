//! SlewSonic · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SlewSonic",
    "rsslsn",
    &[
        Parameter::new("Mute", 0.5).linear(5.0, 25.0).unit("kHz"),
        Parameter::new("Bright", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    biquad_a: [f64; 15],
    last_sample_al: f64,
    last_sample_ar: f64,
    biquad_b: [f64; 15],
    last_sample_bl: f64,
    last_sample_br: f64,
    biquad_c: [f64; 15],
    last_sample_cl: f64,
    last_sample_cr: f64,
    biquad_d: [f64; 15],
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
        let &[control_mute, control_bright] = params;
        let trim: f64 = 2.302585092994046;
        let mut freq = (f64::from(control_mute) * 20000.0 + 5000.0) / sample_rate;
        if freq > 0.499 {
            freq = 0.499;
        }
        self.biquad_d[0] = {
            self.biquad_c[0] = {
                self.biquad_b[0] = {
                    self.biquad_a[0] = freq;
                    self.biquad_a[0]
                };
                self.biquad_b[0]
            };
            self.biquad_c[0]
        };
        self.biquad_a[1] = 2.2469796;
        self.biquad_b[1] = 0.80193774;
        self.biquad_c[1] = 0.55495813;
        self.biquad_d[1] = 0.5;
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
        let [a_wet, b_wet, c_wet] = crate::math::stage_mix(f64::from(control_bright));
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut dry_stage_al: f64 = 0.0;
            let mut dry_stage_bl: f64 = 0.0;
            let mut dry_stage_ar: f64 = 0.0;
            let mut dry_stage_br: f64 = 0.0;
            let dry_final_biquad_l: f64;
            let dry_final_biquad_r: f64;
            let mut out_sample_l: f64;
            let mut out_sample_r: f64;
            if a_wet > 0.0 {
                out_sample_l = self.biquad_a[2] * input_sample_l
                    + self.biquad_a[3] * self.biquad_a[7]
                    + self.biquad_a[4] * self.biquad_a[8]
                    - self.biquad_a[5] * self.biquad_a[9]
                    - self.biquad_a[6] * self.biquad_a[10];
                self.biquad_a[8] = self.biquad_a[7];
                self.biquad_a[7] = input_sample_l;
                input_sample_l = out_sample_l;
                self.biquad_a[10] = self.biquad_a[9];
                self.biquad_a[9] = input_sample_l;
                out_sample_r = self.biquad_a[2] * input_sample_r
                    + self.biquad_a[3] * self.biquad_a[11]
                    + self.biquad_a[4] * self.biquad_a[12]
                    - self.biquad_a[5] * self.biquad_a[13]
                    - self.biquad_a[6] * self.biquad_a[14];
                self.biquad_a[12] = self.biquad_a[11];
                self.biquad_a[11] = input_sample_r;
                input_sample_r = out_sample_r;
                self.biquad_a[14] = self.biquad_a[13];
                self.biquad_a[13] = input_sample_r;
                out_sample_l = (input_sample_l - self.last_sample_al) * trim;
                self.last_sample_al = input_sample_l;
                input_sample_l = out_sample_l;
                dry_stage_al = {
                    input_sample_l = input_sample_l * a_wet + dry_sample_l * (1.0 - a_wet);
                    input_sample_l
                };
                out_sample_r = (input_sample_r - self.last_sample_ar) * trim;
                self.last_sample_ar = input_sample_r;
                input_sample_r = out_sample_r;
                dry_stage_ar = {
                    input_sample_r = input_sample_r * a_wet + dry_sample_r * (1.0 - a_wet);
                    input_sample_r
                };
            }
            if b_wet > 0.0 {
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
                out_sample_l = (input_sample_l - self.last_sample_bl) * trim;
                self.last_sample_bl = input_sample_l;
                input_sample_l = out_sample_l;
                dry_stage_bl = {
                    input_sample_l = input_sample_l * b_wet + dry_stage_al * (1.0 - b_wet);
                    input_sample_l
                };
                out_sample_r = (input_sample_r - self.last_sample_br) * trim;
                self.last_sample_br = input_sample_r;
                input_sample_r = out_sample_r;
                dry_stage_br = {
                    input_sample_r = input_sample_r * b_wet + dry_stage_ar * (1.0 - b_wet);
                    input_sample_r
                };
            }
            if c_wet > 0.0 {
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
                out_sample_l = (input_sample_l - self.last_sample_cl) * trim;
                self.last_sample_cl = input_sample_l;
                input_sample_l = out_sample_l;
                input_sample_l = input_sample_l * c_wet + dry_stage_bl * (1.0 - c_wet);
                out_sample_r = (input_sample_r - self.last_sample_cr) * trim;
                self.last_sample_cr = input_sample_r;
                input_sample_r = out_sample_r;
                input_sample_r = input_sample_r * c_wet + dry_stage_br * (1.0 - c_wet);
            }
            if a_wet > 0.0 {
                dry_final_biquad_l = input_sample_l;
                dry_final_biquad_r = input_sample_r;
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
                input_sample_l = input_sample_l * a_wet + dry_final_biquad_l * (1.0 - a_wet);
                input_sample_r = input_sample_r * a_wet + dry_final_biquad_r * (1.0 - a_wet);
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
