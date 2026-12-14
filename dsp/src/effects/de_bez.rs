//! DeBez · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeBez",
    "rsdebz",
    &[
        Parameter::new("DeBez", 0.5),
        Parameter::new("DeRez", 0.5),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_BL: usize = 1;
const BEZ_CL: usize = 2;
const BEZ_SAMP_L: usize = 5;
const BEZ_AR: usize = 6;
const BEZ_BR: usize = 7;
const BEZ_CR: usize = 8;
const BEZ_SAMP_R: usize = 11;
const BEZ_AVG_IN_SAMP_L: usize = 12;
const BEZ_AVG_IN_SAMP_R: usize = 13;
const BEZ_AVG_OUT_SAMP_L: usize = 14;
const BEZ_AVG_OUT_SAMP_R: usize = 15;
const BEZ_CYCLE: usize = 16;
#[derive(Debug)]
struct State {
    bez_f: [f64; 17],
    rez_a: f64,
    rez_b: f64,
    bit_a: f64,
    bit_b: f64,
    wet_a: f64,
    wet_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            bez_f: [0.0; 17],
            rez_a: 0.5,
            rez_b: 0.5,
            bit_a: 0.5,
            bit_b: 0.5,
            wet_a: 1.0,
            wet_b: 1.0,
            noise: crate::noise::Stereo::default(),
        };
        state.bez_f[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_de_bez, control_de_rez, control_inv_wet] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        self.rez_a = self.rez_b;
        self.rez_b = f64::from(control_de_bez) * 2.0;
        self.bit_a = self.bit_b;
        self.bit_b = f64::from(control_de_rez) * 2.0;
        self.wet_a = self.wet_b;
        self.wet_b = f64::from(control_inv_wet) * 2.0;
        let mut stepped_freq: bool = true;
        if self.rez_b > 1.0 {
            stepped_freq = false;
            self.rez_b = 1.0 - (self.rez_b - 1.0);
        }
        self.rez_b = f64::powf(self.rez_b, 3.0).clamp(0.0005, 1.0);
        let bez_freq_fraction: i32 = (1.0 / self.rez_b) as i32;
        let mut bez_freq_trim: f64 =
            f64::from(bez_freq_fraction) / (f64::from(bez_freq_fraction) + 1.0);
        if stepped_freq {
            self.rez_b = 1.0 / f64::from(bez_freq_fraction);
            bez_freq_trim = 1.0 - self.rez_b * bez_freq_trim;
        } else {
            bez_freq_trim = 1.0 - f64::powf(self.rez_b * 0.5, 1.0 / (self.rez_b * 0.5));
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let rez: f64 = self.rez_a * temp + self.rez_b * (1.0 - temp);
            let mut bit: f64 = self.bit_a * temp + self.bit_b * (1.0 - temp) - 1.0;
            let mut wet: f64 = self.wet_a * temp + self.wet_b * (1.0 - temp) - 1.0;
            let mut dry: f64 = 1.0 - wet;
            wet = wet.clamp(-1.0, 1.0);
            dry = dry.clamp(0.0, 1.0);
            self.bez_f[BEZ_CYCLE] += rez;
            self.bez_f[BEZ_SAMP_L] += input_sample_l * rez;
            self.bez_f[BEZ_SAMP_R] += input_sample_r * rez;
            if self.bez_f[BEZ_CYCLE] > 1.0 {
                if stepped_freq {
                    self.bez_f[BEZ_CYCLE] = 0.0;
                } else {
                    self.bez_f[BEZ_CYCLE] -= 1.0;
                }
                input_sample_l = (self.bez_f[BEZ_SAMP_L] + self.bez_f[BEZ_AVG_IN_SAMP_L]) * 0.5;
                self.bez_f[BEZ_AVG_IN_SAMP_L] = self.bez_f[BEZ_SAMP_L];
                input_sample_r = (self.bez_f[BEZ_SAMP_R] + self.bez_f[BEZ_AVG_IN_SAMP_R]) * 0.5;
                self.bez_f[BEZ_AVG_IN_SAMP_R] = self.bez_f[BEZ_SAMP_R];
                let crush_gate: bool = bit < 0.0;
                bit = 1.0 - f64::abs(bit);
                bit = (bit * 16.0).clamp(0.5, 16.0);
                let bit_factor = f64::powf(2.0, bit);
                input_sample_l *= bit_factor;
                input_sample_l =
                    f64::floor(input_sample_l + (if crush_gate { 0.5 / bit_factor } else { 0.0 }));
                input_sample_l /= bit_factor;
                input_sample_r *= bit_factor;
                input_sample_r =
                    f64::floor(input_sample_r + (if crush_gate { 0.5 / bit_factor } else { 0.0 }));
                input_sample_r /= bit_factor;
                self.bez_f[BEZ_CL] = self.bez_f[BEZ_BL];
                self.bez_f[BEZ_BL] = self.bez_f[BEZ_AL];
                self.bez_f[BEZ_AL] = input_sample_l;
                self.bez_f[BEZ_SAMP_L] = 0.0;
                self.bez_f[BEZ_CR] = self.bez_f[BEZ_BR];
                self.bez_f[BEZ_BR] = self.bez_f[BEZ_AR];
                self.bez_f[BEZ_AR] = input_sample_r;
                self.bez_f[BEZ_SAMP_R] = 0.0;
            }
            let x_: f64 = self.bez_f[BEZ_CYCLE] * bez_freq_trim;
            let cb_lfreq: f64 = self.bez_f[BEZ_CL] * (1.0 - x_) + self.bez_f[BEZ_BL] * x_;
            let ba_lfreq: f64 = self.bez_f[BEZ_BL] * (1.0 - x_) + self.bez_f[BEZ_AL] * x_;
            let cba_lfreq: f64 =
                (self.bez_f[BEZ_BL] + cb_lfreq * (1.0 - x_) + ba_lfreq * x_) * 0.125;
            input_sample_l = cba_lfreq + self.bez_f[BEZ_AVG_OUT_SAMP_L];
            self.bez_f[BEZ_AVG_OUT_SAMP_L] = cba_lfreq;
            let cb_rfreq: f64 = self.bez_f[BEZ_CR] * (1.0 - x_) + self.bez_f[BEZ_BR] * x_;
            let ba_rfreq: f64 = self.bez_f[BEZ_BR] * (1.0 - x_) + self.bez_f[BEZ_AR] * x_;
            let cba_rfreq: f64 =
                (self.bez_f[BEZ_BR] + cb_rfreq * (1.0 - x_) + ba_rfreq * x_) * 0.125;
            input_sample_r = cba_rfreq + self.bez_f[BEZ_AVG_OUT_SAMP_R];
            self.bez_f[BEZ_AVG_OUT_SAMP_R] = cba_rfreq;
            input_sample_l = wet * input_sample_l + dry * dry_sample_l;
            input_sample_r = wet * input_sample_r + dry * dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
