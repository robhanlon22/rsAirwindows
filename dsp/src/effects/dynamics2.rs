//! Dynamics2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dynamics2",
    "rsdyn2",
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
const BEZ_AR: usize = 6;
const BEZ_BR: usize = 7;
const BEZ_CR: usize = 8;
const BEZ_SAMP_R: usize = 11;
const BEZ_CYCLE: usize = 12;
#[derive(Debug)]
struct State {
    bez_comp_f: [f64; 13],
    bez_max_f: f64,
    bez_comp_s: [f64; 13],
    bez_gate: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            bez_comp_f: [0.0; 13],
            bez_max_f: 0.0,
            bez_comp_s: [0.0; 13],
            bez_gate: 2.0,
            noise: crate::noise::Stereo::default(),
        };
        state.bez_comp_f[BEZ_CYCLE] = 1.0;
        state.bez_comp_s[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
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
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r))
                > gate + slo_rez * self.bez_gate
            {
                self.bez_gate = (self.bez_gate * overallscale * 3.0 + 3.0) * (0.25 / overallscale);
            } else {
                self.bez_gate = f64::max(0.0, self.bez_gate - slo_rez * slo_rez);
            }
            if bez_c_thresh > 0.0 {
                input_sample_l *= bez_c_thresh * 0.5 + 1.0;
                input_sample_r *= bez_c_thresh * 0.5 + 1.0;
            }
            self.bez_comp_f[BEZ_CYCLE] += bez_rez;
            self.bez_comp_f[BEZ_SAMP_L] += f64::abs(input_sample_l) * bez_rez;
            self.bez_comp_f[BEZ_SAMP_R] += f64::abs(input_sample_r) * bez_rez;
            self.bez_max_f = f64::max(
                self.bez_max_f,
                f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)),
            );
            if self.bez_comp_f[BEZ_CYCLE] > 1.0 {
                self.bez_comp_f[BEZ_CYCLE] -= 1.0;
                if self.bez_max_f < gate {
                    self.bez_comp_f[BEZ_SAMP_L] = self.bez_max_f / gate;
                }
                if self.bez_comp_f[BEZ_SAMP_L] < gate {
                    self.bez_comp_f[BEZ_SAMP_L] = 0.0;
                }
                self.bez_comp_f[BEZ_CL] = self.bez_comp_f[BEZ_BL];
                self.bez_comp_f[BEZ_BL] = self.bez_comp_f[BEZ_AL];
                self.bez_comp_f[BEZ_AL] = self.bez_comp_f[BEZ_SAMP_L];
                self.bez_comp_f[BEZ_SAMP_L] = 0.0;
                if self.bez_max_f < gate {
                    self.bez_comp_f[BEZ_SAMP_R] = self.bez_max_f / gate;
                }
                if self.bez_comp_f[BEZ_SAMP_R] < gate {
                    self.bez_comp_f[BEZ_SAMP_R] = 0.0;
                }
                self.bez_comp_f[BEZ_CR] = self.bez_comp_f[BEZ_BR];
                self.bez_comp_f[BEZ_BR] = self.bez_comp_f[BEZ_AR];
                self.bez_comp_f[BEZ_AR] = self.bez_comp_f[BEZ_SAMP_R];
                self.bez_comp_f[BEZ_SAMP_R] = 0.0;
                self.bez_max_f = 0.0;
            }
            self.bez_comp_s[BEZ_CYCLE] += slo_rez;
            self.bez_comp_s[BEZ_SAMP_L] += f64::abs(input_sample_l) * slo_rez;
            self.bez_comp_s[BEZ_SAMP_R] += f64::abs(input_sample_r) * slo_rez;
            if self.bez_comp_s[BEZ_CYCLE] > 1.0 {
                self.bez_comp_s[BEZ_CYCLE] -= 1.0;
                if self.bez_comp_s[BEZ_SAMP_L] < gate {
                    self.bez_comp_s[BEZ_SAMP_L] = 0.0;
                }
                self.bez_comp_s[BEZ_CL] = self.bez_comp_s[BEZ_BL];
                self.bez_comp_s[BEZ_BL] = self.bez_comp_s[BEZ_AL];
                self.bez_comp_s[BEZ_AL] = self.bez_comp_s[BEZ_SAMP_L];
                self.bez_comp_s[BEZ_SAMP_L] = 0.0;
                if self.bez_comp_s[BEZ_SAMP_R] < gate {
                    self.bez_comp_s[BEZ_SAMP_R] = 0.0;
                }
                self.bez_comp_s[BEZ_CR] = self.bez_comp_s[BEZ_BR];
                self.bez_comp_s[BEZ_BR] = self.bez_comp_s[BEZ_AR];
                self.bez_comp_s[BEZ_AR] = self.bez_comp_s[BEZ_SAMP_R];
                self.bez_comp_s[BEZ_SAMP_R] = 0.0;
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
            let mut cba_fade: f64 = (cbasl * -cba_max + cbafl * cba_max + 1.0) * 0.5;
            if bez_c_thresh > 0.0 {
                input_sample_l *= 1.0
                    - f64::min(
                        (cbasl * (1.0 - cba_fade) + cbafl * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            }
            let cbfr: f64 = self.bez_comp_f[BEZ_CR] * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                + self.bez_comp_f[BEZ_BR] * self.bez_comp_f[BEZ_CYCLE];
            let bafr: f64 = self.bez_comp_f[BEZ_BR] * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                + self.bez_comp_f[BEZ_AR] * self.bez_comp_f[BEZ_CYCLE];
            let cbafr: f64 = (self.bez_comp_f[BEZ_BR]
                + cbfr * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                + bafr * self.bez_comp_f[BEZ_CYCLE])
                * 0.5;
            let cbsr: f64 = self.bez_comp_s[BEZ_CR] * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                + self.bez_comp_s[BEZ_BR] * self.bez_comp_s[BEZ_CYCLE];
            let basr: f64 = self.bez_comp_s[BEZ_BR] * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                + self.bez_comp_s[BEZ_AR] * self.bez_comp_s[BEZ_CYCLE];
            let cbasr: f64 = (self.bez_comp_s[BEZ_BR]
                + cbsr * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                + basr * self.bez_comp_s[BEZ_CYCLE])
                * 0.5;
            cba_max = f64::max(cbasr, cbafr);
            if cba_max > 0.0 {
                cba_max = 1.0 / cba_max;
            }
            cba_fade = (cbasr * -cba_max + cbafr * cba_max + 1.0) * 0.5;
            if bez_c_thresh > 0.0 {
                input_sample_r *= 1.0
                    - f64::min(
                        (cbasr * (1.0 - cba_fade) + cbafr * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            }
            if self.bez_gate < 1.0 && gate > 0.0 {
                input_sample_l *= self.bez_gate;
                input_sample_r *= self.bez_gate;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
