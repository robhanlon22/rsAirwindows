//! Air4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Air4",
    "rsaiyu",
    &[
        Parameter::new("Air", 0.5),
        Parameter::new("Gnd", 0.5),
        Parameter::new("DarkF", 0.52),
        Parameter::new("Ratio", 0.0),
    ],
);

const PV_AL1: usize = 0;
const PV_SL1: usize = 1;
const ACC_SL1: usize = 2;
const ACC2_SL1: usize = 3;
const PV_AL2: usize = 4;
const PV_SL2: usize = 5;
const ACC_SL2: usize = 6;
const ACC2_SL2: usize = 7;
const PV_AL3: usize = 8;
const PV_SL3: usize = 9;
const ACC_SL3: usize = 10;
const PV_AL4: usize = 11;
const PV_SL4: usize = 12;
const GNDAVG_L: usize = 13;
const OUT_AL: usize = 14;
const GAIN_AL: usize = 15;
const LAST_SL: usize = 16;
const PV_AR1: usize = 17;
const PV_SR1: usize = 18;
const ACC_SR1: usize = 19;
const ACC2_SR1: usize = 20;
const PV_AR2: usize = 21;
const PV_SR2: usize = 22;
const ACC_SR2: usize = 23;
const ACC2_SR2: usize = 24;
const PV_AR3: usize = 25;
const PV_SR3: usize = 26;
const ACC_SR3: usize = 27;
const PV_AR4: usize = 28;
const PV_SR4: usize = 29;
const GNDAVG_R: usize = 30;
const OUT_AR: usize = 31;
const GAIN_AR: usize = 32;
const LAST_SR: usize = 33;
#[derive(Debug)]
struct State {
    air: [f64; 34],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            air: [0.0; 34],
            noise: crate::noise::Stereo::default(),
        }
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
        let &[control_air, control_gnd, control_dark_f, control_ratio] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut air_gain = f64::from(control_air) * 2.0;
        if air_gain > 1.0 {
            air_gain = f64::powf(air_gain, 3.0 + f64::sqrt(overallscale));
        }
        let gnd_gain = f64::from(control_gnd) * 2.0;
        let thresh_sinew = f64::powf(f64::from(control_dark_f), 2.0) / overallscale;
        let depth_sinew = f64::from(control_ratio);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.air[PV_SL4] = self.air[PV_AL4] - self.air[PV_AL3];
            self.air[PV_SL3] = self.air[PV_AL3] - self.air[PV_AL2];
            self.air[PV_SL2] = self.air[PV_AL2] - self.air[PV_AL1];
            self.air[PV_SL1] = self.air[PV_AL1] - input_sample_l;
            self.air[ACC_SL3] = self.air[PV_SL4] - self.air[PV_SL3];
            self.air[ACC_SL2] = self.air[PV_SL3] - self.air[PV_SL2];
            self.air[ACC_SL1] = self.air[PV_SL2] - self.air[PV_SL1];
            self.air[ACC2_SL2] = self.air[ACC_SL3] - self.air[ACC_SL2];
            self.air[ACC2_SL1] = self.air[ACC_SL2] - self.air[ACC_SL1];
            self.air[OUT_AL] = -(self.air[PV_AL1] + self.air[PV_SL3] + self.air[ACC2_SL2]
                - (self.air[ACC2_SL2] + self.air[ACC2_SL1]) * 0.5);
            self.air[GAIN_AL] *= 0.5;
            self.air[GAIN_AL] += f64::abs(dry_sample_l - self.air[OUT_AL]) * 0.5;
            if self.air[GAIN_AL] > 0.3 * f64::sqrt(overallscale) {
                self.air[GAIN_AL] = 0.3 * f64::sqrt(overallscale);
            }
            self.air[PV_AL4] = self.air[PV_AL3];
            self.air[PV_AL3] = self.air[PV_AL2];
            self.air[PV_AL2] = self.air[PV_AL1];
            self.air[PV_AL1] = self.air[GAIN_AL] * self.air[OUT_AL] + dry_sample_l;
            let mut gnd: f64 = dry_sample_l
                - (self.air[OUT_AL] * 0.5 + dry_sample_l * (0.457 - 0.017 * overallscale));
            let mut temp: f64 = (gnd + self.air[GNDAVG_L]) * 0.5;
            self.air[GNDAVG_L] = gnd;
            gnd = temp;
            input_sample_l = (dry_sample_l - gnd) * air_gain + gnd * gnd_gain;
            self.air[PV_SR4] = self.air[PV_AR4] - self.air[PV_AR3];
            self.air[PV_SR3] = self.air[PV_AR3] - self.air[PV_AR2];
            self.air[PV_SR2] = self.air[PV_AR2] - self.air[PV_AR1];
            self.air[PV_SR1] = self.air[PV_AR1] - input_sample_r;
            self.air[ACC_SR3] = self.air[PV_SR4] - self.air[PV_SR3];
            self.air[ACC_SR2] = self.air[PV_SR3] - self.air[PV_SR2];
            self.air[ACC_SR1] = self.air[PV_SR2] - self.air[PV_SR1];
            self.air[ACC2_SR2] = self.air[ACC_SR3] - self.air[ACC_SR2];
            self.air[ACC2_SR1] = self.air[ACC_SR2] - self.air[ACC_SR1];
            self.air[OUT_AR] = -(self.air[PV_AR1] + self.air[PV_SR3] + self.air[ACC2_SR2]
                - (self.air[ACC2_SR2] + self.air[ACC2_SR1]) * 0.5);
            self.air[GAIN_AR] *= 0.5;
            self.air[GAIN_AR] += f64::abs(dry_sample_r - self.air[OUT_AR]) * 0.5;
            if self.air[GAIN_AR] > 0.3 * f64::sqrt(overallscale) {
                self.air[GAIN_AR] = 0.3 * f64::sqrt(overallscale);
            }
            self.air[PV_AR4] = self.air[PV_AR3];
            self.air[PV_AR3] = self.air[PV_AR2];
            self.air[PV_AR2] = self.air[PV_AR1];
            self.air[PV_AR1] = self.air[GAIN_AR] * self.air[OUT_AR] + dry_sample_r;
            gnd = dry_sample_r
                - (self.air[OUT_AR] * 0.5 + dry_sample_r * (0.457 - 0.017 * overallscale));
            temp = (gnd + self.air[GNDAVG_R]) * 0.5;
            self.air[GNDAVG_R] = gnd;
            gnd = temp;
            input_sample_r = (dry_sample_r - gnd) * air_gain + gnd * gnd_gain;
            temp = input_sample_l;
            temp = temp.clamp(-1.0, 1.0);
            let mut sinew: f64 = thresh_sinew * f64::cos(self.air[LAST_SL] * self.air[LAST_SL]);
            if temp - self.air[LAST_SL] > sinew {
                temp = self.air[LAST_SL] + sinew;
            }
            if -(temp - self.air[LAST_SL]) > sinew {
                temp = self.air[LAST_SL] - sinew;
            }
            self.air[LAST_SL] = temp;
            self.air[LAST_SL] = self.air[LAST_SL].clamp(-1.0, 1.0);
            input_sample_l = input_sample_l * (1.0 - depth_sinew) + self.air[LAST_SL] * depth_sinew;
            temp = input_sample_r;
            temp = temp.clamp(-1.0, 1.0);
            sinew = thresh_sinew * f64::cos(self.air[LAST_SR] * self.air[LAST_SR]);
            if temp - self.air[LAST_SR] > sinew {
                temp = self.air[LAST_SR] + sinew;
            }
            if -(temp - self.air[LAST_SR]) > sinew {
                temp = self.air[LAST_SR] - sinew;
            }
            self.air[LAST_SR] = temp;
            self.air[LAST_SR] = self.air[LAST_SR].clamp(-1.0, 1.0);
            input_sample_r = input_sample_r * (1.0 - depth_sinew) + self.air[LAST_SR] * depth_sinew;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
