//! Air3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Air3",
    "rsaiyt",
    &[Parameter::new("Air", 0.5), Parameter::new("Gnd", 0.5)],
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
const PV_AR1: usize = 16;
const PV_SR1: usize = 17;
const ACC_SR1: usize = 18;
const ACC2_SR1: usize = 19;
const PV_AR2: usize = 20;
const PV_SR2: usize = 21;
const ACC_SR2: usize = 22;
const ACC2_SR2: usize = 23;
const PV_AR3: usize = 24;
const PV_SR3: usize = 25;
const ACC_SR3: usize = 26;
const PV_AR4: usize = 27;
const PV_SR4: usize = 28;
const GNDAVG_R: usize = 29;
const OUT_AR: usize = 30;
const GAIN_AR: usize = 31;
#[derive(Debug, Default)]
struct State {
    air: [f64; 32],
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
        let &[control_air, control_gnd] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut air_gain = f64::from(control_air) * 2.0;
        if air_gain > 1.0 {
            air_gain = f64::powf(air_gain, 3.0 + f64::sqrt(overallscale));
        }
        let gnd_gain = f64::from(control_gnd) * 2.0;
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
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
