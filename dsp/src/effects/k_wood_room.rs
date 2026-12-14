//! kWoodRoom · Airwindows (MIT)
use crate::reverb::matrix::{EarlyMatrix, LateMatrix, Topology};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kWoodRoom",
    "rskwdr",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 0.5),
        Parameter::new("Filter", 0.25),
        Parameter::new("EarlyRF", 0.5),
        Parameter::new("Positin", 0.75),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_AR: usize = 1;
const BEZ_BL: usize = 2;
const BEZ_BR: usize = 3;
const BEZ_CL: usize = 4;
const BEZ_CR: usize = 5;
const BEZ_SAMP_L: usize = 6;
const BEZ_SAMP_R: usize = 7;
const BEZ_IIRL: usize = 8;
const BEZ_IIRR: usize = 9;
const BEZ_CYCLE: usize = 10;
const LATE_DELAYS: [[usize; 6]; 6] = [
    [154, 832, 109, 685, 33, 12],
    [27, 30, 339, 499, 296, 169],
    [169, 831, 15, 411, 238, 68],
    [0, 8, 655, 581, 465, 173],
    [3, 96, 573, 243, 30, 188],
    [291, 11, 372, 574, 100, 598],
];
#[derive(Debug)]
struct State {
    early: EarlyMatrix,
    late: LateMatrix,
    bez: [f64; 11],
    bez_f: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            early: EarlyMatrix::initialize(LATE_DELAYS, old.as_deref_mut().map(|s| &mut s.early)),
            late: LateMatrix::initialize(LATE_DELAYS, old.map(|s| &mut s.late)),
            bez: [0.0; 11],
            bez_f: [0.0; 11],
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state.bez_f[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_regen, control_derez, control_filter, control_early_rf, control_positin, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let fdb6ck: f64 = (0.0009765625 + 0.0009765625 + 0.001953125) * 0.3333333;
        let reg6n: f64 =
            (1.0 - f64::powf(1.0 - f64::from(control_regen), 1.618033988749894)) * fdb6ck;
        let mut derez = f64::from(control_derez) * 2.0;
        let mut stepped: bool = true;
        if derez > 1.0 {
            stepped = false;
            derez = 1.0 - (derez - 1.0);
        }
        derez = (derez / overallscale).clamp(0.0005, 1.0);
        let bez_fraction: i32 = (1.0 / derez) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        if stepped {
            derez = 1.0 / f64::from(bez_fraction);
            bez_trim = 1.0 - derez * bez_trim;
        } else {
            derez /= 2.0 / f64::powf(overallscale, 0.5 - (overallscale - 1.0) * 0.0375);
            bez_trim = 1.0 - f64::powf(derez * 0.5, 1.0 / (derez * 0.5));
        }
        let mut derez_freq = f64::from(control_filter) * 2.0;
        let mut stepped_freq: bool = true;
        if derez_freq > 1.0 {
            stepped_freq = false;
            derez_freq = 1.0 - (derez_freq - 1.0);
        }
        derez_freq = derez_freq.clamp(0.0005, 1.0);
        let bez_freq_fraction: i32 = (1.0 / derez_freq) as i32;
        let mut bez_freq_trim: f64 =
            f64::from(bez_freq_fraction) / (f64::from(bez_freq_fraction) + 1.0);
        if stepped_freq {
            derez_freq = 1.0 / f64::from(bez_freq_fraction);
            bez_freq_trim = 1.0 - derez_freq * bez_freq_trim;
        } else {
            bez_freq_trim = 1.0 - f64::powf(derez_freq * 0.5, 1.0 / (derez_freq * 0.5));
        }
        let early_loudness = f64::powf(f64::from(control_early_rf), 2.0);
        self.early.set_position(control_positin);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.bez[BEZ_CYCLE] += derez;
            self.bez[BEZ_SAMP_L] += input_sample_l * derez;
            self.bez[BEZ_SAMP_R] += input_sample_r * derez;
            if self.bez[BEZ_CYCLE] > 1.0 {
                if stepped {
                    self.bez[BEZ_CYCLE] = 0.0;
                } else {
                    self.bez[BEZ_CYCLE] -= 1.0;
                }
                input_sample_l = self.bez[BEZ_SAMP_L];
                input_sample_r = self.bez[BEZ_SAMP_R];
                let [early_reflection_l, early_reflection_r] =
                    self.early.process([input_sample_l, input_sample_r]);
                input_sample_l -= early_reflection_l;
                input_sample_r -= early_reflection_r;
                [input_sample_l, input_sample_r] = self.late.process(
                    [input_sample_l, input_sample_r],
                    reg6n,
                    0.001953125,
                    Topology::Householder,
                );
                self.bez_f[BEZ_CYCLE] += derez_freq;
                self.bez_f[BEZ_SAMP_L] += input_sample_l * derez_freq;
                self.bez_f[BEZ_SAMP_R] += input_sample_r * derez_freq;
                if self.bez_f[BEZ_CYCLE] > 1.0 {
                    if stepped_freq {
                        self.bez_f[BEZ_CYCLE] = 0.0;
                    } else {
                        self.bez_f[BEZ_CYCLE] -= 1.0;
                    }
                    self.bez_f[BEZ_CL] = self.bez_f[BEZ_BL];
                    self.bez_f[BEZ_BL] = self.bez_f[BEZ_AL];
                    self.bez_f[BEZ_AL] = self.bez_f[BEZ_SAMP_L];
                    self.bez_f[BEZ_SAMP_L] = 0.0;
                    self.bez_f[BEZ_CR] = self.bez_f[BEZ_BR];
                    self.bez_f[BEZ_BR] = self.bez_f[BEZ_AR];
                    self.bez_f[BEZ_AR] = self.bez_f[BEZ_SAMP_R];
                    self.bez_f[BEZ_SAMP_R] = 0.0;
                }
                let x_: f64 = self.bez_f[BEZ_CYCLE] * bez_freq_trim;
                let cb_lfreq: f64 = self.bez_f[BEZ_CL] * (1.0 - x_) + self.bez_f[BEZ_BL] * x_;
                let ba_lfreq: f64 = self.bez_f[BEZ_BL] * (1.0 - x_) + self.bez_f[BEZ_AL] * x_;
                input_sample_l =
                    (self.bez_f[BEZ_BL] + cb_lfreq * (1.0 - x_) + ba_lfreq * x_) * 0.125;
                let cb_rfreq: f64 = self.bez_f[BEZ_CR] * (1.0 - x_) + self.bez_f[BEZ_BR] * x_;
                let ba_rfreq: f64 = self.bez_f[BEZ_BR] * (1.0 - x_) + self.bez_f[BEZ_AR] * x_;
                input_sample_r =
                    (self.bez_f[BEZ_BR] + cb_rfreq * (1.0 - x_) + ba_rfreq * x_) * 0.125;
                input_sample_l = {
                    self.bez_f[BEZ_IIRL] =
                        input_sample_l * derez_freq + self.bez_f[BEZ_IIRL] * (1.0 - derez_freq);
                    self.bez_f[BEZ_IIRL]
                };
                input_sample_r = {
                    self.bez_f[BEZ_IIRR] =
                        input_sample_r * derez_freq + self.bez_f[BEZ_IIRR] * (1.0 - derez_freq);
                    self.bez_f[BEZ_IIRR]
                };
                input_sample_l += early_reflection_l * early_loudness;
                input_sample_r += early_reflection_r * early_loudness;
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let x_: f64 = self.bez[BEZ_CYCLE] * bez_trim;
            let cbl: f64 = self.bez[BEZ_CL] * (1.0 - x_) + self.bez[BEZ_BL] * x_;
            let cbr: f64 = self.bez[BEZ_CR] * (1.0 - x_) + self.bez[BEZ_BR] * x_;
            let bal: f64 = self.bez[BEZ_BL] * (1.0 - x_) + self.bez[BEZ_AL] * x_;
            let bar: f64 = self.bez[BEZ_BR] * (1.0 - x_) + self.bez[BEZ_AR] * x_;
            input_sample_l = (self.bez[BEZ_BL] + cbl * (1.0 - x_) + bal * x_) * -0.25;
            input_sample_r = (self.bez[BEZ_BR] + cbr * (1.0 - x_) + bar * x_) * -0.25;
            input_sample_l = {
                self.bez[BEZ_IIRL] = input_sample_l * derez + self.bez[BEZ_IIRL] * (1.0 - derez);
                self.bez[BEZ_IIRL]
            };
            input_sample_r = {
                self.bez[BEZ_IIRR] = input_sample_r * derez + self.bez[BEZ_IIRR] * (1.0 - derez);
                self.bez[BEZ_IIRR]
            };
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
