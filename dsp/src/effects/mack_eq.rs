//! MackEQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MackEQ",
    "rsmkeq",
    &[
        Parameter::new("Trim", 0.1),
        Parameter::new("Hi", 0.5),
        Parameter::new("Lo", 0.5),
        Parameter::new("Gain", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_cl: f64,
    iir_sample_dl: f64,
    iir_sample_el: f64,
    iir_sample_fl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    iir_sample_er: f64,
    iir_sample_fr: f64,
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    biquad_c: [f64; 15],
    biquad_d: [f64; 15],
    noise: crate::noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_trim, control_hi, control_lo, control_gain, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut in_trim = f64::from(control_trim) * 10.0;
        in_trim *= in_trim;
        let gain_high = f64::powf(f64::from(control_hi), 2.0) * 4.0;
        let out_high: f64 = f64::from(control_hi.sqrt());
        let gain_bass = f64::powf(f64::from(control_lo), 2.0) * 4.0;
        let out_bass: f64 = f64::from(control_lo.sqrt());
        let out_pad = f64::from(control_gain);
        let wet = f64::from(control_dry_wet);
        let iir_amount_a: f64 = 0.001860867 / overallscale;
        let iir_amount_b: f64 = 0.000287496 / overallscale;
        let iir_bass_mid: f64 = 0.159 / overallscale;
        let iir_mid_high: f64 = 0.236 / overallscale;
        self.biquad_d[0] = {
            self.biquad_c[0] = {
                self.biquad_b[0] = {
                    self.biquad_a[0] = 19160.0 / sample_rate;
                    self.biquad_a[0]
                };
                self.biquad_b[0]
            };
            self.biquad_c[0]
        };
        self.biquad_a[1] = 0.431684981684982;
        self.biquad_b[1] = 1.1582298;
        self.biquad_c[1] = 0.657027382751269;
        self.biquad_d[1] = 1.076210852946577;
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
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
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
            if f64::abs(self.iir_sample_cl) < 1.18e-37 {
                self.iir_sample_cl = 0.0;
            }
            self.iir_sample_cl =
                self.iir_sample_cl * (1.0 - iir_bass_mid) + input_sample_l * iir_bass_mid;
            if f64::abs(self.iir_sample_cr) < 1.18e-37 {
                self.iir_sample_cr = 0.0;
            }
            self.iir_sample_cr =
                self.iir_sample_cr * (1.0 - iir_bass_mid) + input_sample_r * iir_bass_mid;
            let mut bass_sample_l: f64 = self.iir_sample_cl;
            let mut mid_sample_l: f64 = input_sample_l - bass_sample_l;
            let mut bass_sample_r: f64 = self.iir_sample_cr;
            let mut mid_sample_r: f64 = input_sample_r - bass_sample_r;
            if gain_bass != 1.0 {
                bass_sample_l *= gain_bass;
                bass_sample_r *= gain_bass;
            }
            bass_sample_l = bass_sample_l.clamp(-1.0, 1.0);
            bass_sample_l -= f64::powf(bass_sample_l, 5.0) * 0.1768;
            bass_sample_r = bass_sample_r.clamp(-1.0, 1.0);
            bass_sample_r -= f64::powf(bass_sample_r, 5.0) * 0.1768;
            if f64::abs(self.iir_sample_dl) < 1.18e-37 {
                self.iir_sample_dl = 0.0;
            }
            self.iir_sample_dl =
                self.iir_sample_dl * (1.0 - iir_bass_mid) + bass_sample_l * iir_bass_mid;
            bass_sample_l = self.iir_sample_dl;
            if f64::abs(self.iir_sample_dr) < 1.18e-37 {
                self.iir_sample_dr = 0.0;
            }
            self.iir_sample_dr =
                self.iir_sample_dr * (1.0 - iir_bass_mid) + bass_sample_r * iir_bass_mid;
            bass_sample_r = self.iir_sample_dr;
            if f64::abs(self.iir_sample_el) < 1.18e-37 {
                self.iir_sample_el = 0.0;
            }
            self.iir_sample_el =
                self.iir_sample_el * (1.0 - iir_mid_high) + mid_sample_l * iir_mid_high;
            let mut high_sample_l: f64 = mid_sample_l - self.iir_sample_el;
            mid_sample_l = self.iir_sample_el;
            if f64::abs(self.iir_sample_er) < 1.18e-37 {
                self.iir_sample_er = 0.0;
            }
            self.iir_sample_er =
                self.iir_sample_er * (1.0 - iir_mid_high) + mid_sample_r * iir_mid_high;
            let mut high_sample_r: f64 = mid_sample_r - self.iir_sample_er;
            mid_sample_r = self.iir_sample_er;
            if f64::abs(self.iir_sample_fl) < 1.18e-37 {
                self.iir_sample_fl = 0.0;
            }
            self.iir_sample_fl =
                self.iir_sample_fl * (1.0 - iir_mid_high) + high_sample_l * iir_mid_high;
            high_sample_l -= self.iir_sample_fl;
            if f64::abs(self.iir_sample_fr) < 1.18e-37 {
                self.iir_sample_fr = 0.0;
            }
            self.iir_sample_fr =
                self.iir_sample_fr * (1.0 - iir_mid_high) + high_sample_r * iir_mid_high;
            high_sample_r -= self.iir_sample_fr;
            if gain_high != 1.0 {
                high_sample_l *= gain_high;
                high_sample_r *= gain_high;
            }
            high_sample_l = high_sample_l.clamp(-1.0, 1.0);
            high_sample_l -= f64::powf(high_sample_l, 5.0) * 0.1768;
            high_sample_r = high_sample_r.clamp(-1.0, 1.0);
            high_sample_r -= f64::powf(high_sample_r, 5.0) * 0.1768;
            input_sample_l =
                (bass_sample_l * out_bass + mid_sample_l + high_sample_l * out_high) * 4.0;
            input_sample_r =
                (bass_sample_r * out_bass + mid_sample_r + high_sample_r * out_high) * 4.0;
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
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l -= f64::powf(input_sample_l, 5.0) * 0.1768;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r -= f64::powf(input_sample_r, 5.0) * 0.1768;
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
            if out_pad != 1.0 {
                input_sample_l *= out_pad;
                input_sample_r *= out_pad;
            }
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
