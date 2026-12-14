//! Dynamics2Mono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "Dynamics2Mono",
    "rsdym2",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_BL: usize = 1;
const BEZ_CL: usize = 2;
const BEZ_SAMP_L: usize = 5;
const BEZ_CYCLE: usize = 6;
#[derive(Debug)]
struct State {
    bez_comp_f: [f64; 7],
    bez_max_f: f64,
    bez_comp_s: [f64; 7],
    bez_gate: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            bez_comp_f: [0.0; 7],
            bez_max_f: 0.0,
            bez_comp_s: [0.0; 7],
            bez_gate: 2.0,
            fpd: 123456789,
        };
        state.bez_comp_f[BEZ_CYCLE] = 1.0;
        state.bez_comp_s[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresh, control_attack, control_release, control_gate] = params;
        let overallscale = crate::math::scale(sample_rate);
        let bez_c_thresh = f64::powf(1.0 - f64::from(control_thresh), 6.0) * 8.0;
        let mut bez_rez = f64::powf(1.0 - f64::from(control_attack), 8.0) / overallscale;
        let mut slo_rez = f64::powf(1.0 - f64::from(control_release), 12.0) / overallscale;
        slo_rez = (slo_rez - bez_rez * 0.5).clamp(1e-05, 1.0);
        bez_rez = bez_rez.clamp(0.0001, 1.0);
        let gate: f64 = f64::powf(
            f64::powf(f64::from(control_gate), 4.0),
            f64::sqrt(bez_c_thresh + 1.0),
        );
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = crate::noise::denormal(*left_sample, self.fpd);
            if f64::abs(input_sample_l) > gate + slo_rez * self.bez_gate {
                self.bez_gate = (self.bez_gate * overallscale * 3.0 + 3.0) * (0.25 / overallscale);
            } else {
                self.bez_gate = f64::max(0.0, self.bez_gate - slo_rez * slo_rez);
            }
            if bez_c_thresh > 0.0 {
                input_sample_l *= bez_c_thresh * 0.5 + 1.0;
            }
            self.bez_comp_f[BEZ_CYCLE] += bez_rez;
            self.bez_comp_f[BEZ_SAMP_L] += f64::abs(input_sample_l) * bez_rez;
            self.bez_max_f = f64::max(self.bez_max_f, f64::abs(input_sample_l));
            if self.bez_comp_f[BEZ_CYCLE] > 1.0 {
                if self.bez_max_f < gate {
                    self.bez_comp_f[BEZ_SAMP_L] = self.bez_max_f / gate;
                }
                if self.bez_comp_f[BEZ_SAMP_L] < gate {
                    self.bez_comp_f[BEZ_SAMP_L] = 0.0;
                }
                self.bez_comp_f[BEZ_CYCLE] -= 1.0;
                self.bez_comp_f[BEZ_CL] = self.bez_comp_f[BEZ_BL];
                self.bez_comp_f[BEZ_BL] = self.bez_comp_f[BEZ_AL];
                self.bez_comp_f[BEZ_AL] = self.bez_comp_f[BEZ_SAMP_L];
                self.bez_comp_f[BEZ_SAMP_L] = 0.0;
                self.bez_max_f = 0.0;
            }
            self.bez_comp_s[BEZ_CYCLE] += slo_rez;
            self.bez_comp_s[BEZ_SAMP_L] += f64::abs(input_sample_l) * slo_rez;
            if self.bez_comp_s[BEZ_CYCLE] > 1.0 {
                if self.bez_comp_s[BEZ_SAMP_L] < gate {
                    self.bez_comp_s[BEZ_SAMP_L] = 0.0;
                }
                self.bez_comp_s[BEZ_CYCLE] -= 1.0;
                self.bez_comp_s[BEZ_CL] = self.bez_comp_s[BEZ_BL];
                self.bez_comp_s[BEZ_BL] = self.bez_comp_s[BEZ_AL];
                self.bez_comp_s[BEZ_AL] = self.bez_comp_s[BEZ_SAMP_L];
                self.bez_comp_s[BEZ_SAMP_L] = 0.0;
            }
            let cbfl: f64 = self.bez_comp_f[BEZ_CL] * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                + self.bez_comp_f[BEZ_BL] * self.bez_comp_f[BEZ_CYCLE];
            let bafl: f64 = self.bez_comp_f[BEZ_BL] * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                + self.bez_comp_f[BEZ_AL] * self.bez_comp_f[BEZ_CYCLE];
            let cbafl: f64 = (self.bez_comp_f[BEZ_BL]
                + cbfl * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                + bafl * self.bez_comp_f[BEZ_CYCLE])
                * 0.5;
            let cbsl: f64 = self.bez_comp_s[BEZ_CL] * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                + self.bez_comp_s[BEZ_BL] * self.bez_comp_s[BEZ_CYCLE];
            let basl: f64 = self.bez_comp_s[BEZ_BL] * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                + self.bez_comp_s[BEZ_AL] * self.bez_comp_s[BEZ_CYCLE];
            let cbasl: f64 = (self.bez_comp_s[BEZ_BL]
                + cbsl * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                + basl * self.bez_comp_s[BEZ_CYCLE])
                * 0.5;
            let mut cba_max: f64 = f64::max(cbasl, cbafl);
            if cba_max > 0.0 {
                cba_max = 1.0 / cba_max;
            }
            let cba_fade: f64 = (cbasl * -cba_max + cbafl * cba_max + 1.0) * 0.5;
            if bez_c_thresh > 0.0 {
                input_sample_l *= 1.0
                    - f64::min(
                        (cbasl * (1.0 - cba_fade) + cbafl * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            }
            if self.bez_gate < 1.0 && gate > 0.0 {
                input_sample_l *= self.bez_gate;
            }

            let expon: i32 = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample_l += (f64::from(self.fpd) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
        }
    }
}
