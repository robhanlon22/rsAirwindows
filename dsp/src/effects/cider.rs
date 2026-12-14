//! Cider · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Cider",
    "rscidr",
    &[
        Parameter::new("Hardns", 0.7),
        Parameter::new("Persnlty", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Drive", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    b_r: [f64; 35],
    last_sample_r: f64,
    b_l: [f64; 35],
    last_sample_l: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            b_r: [0.0; 35],
            last_sample_r: 0.0,
            b_l: [0.0; 35],
            last_sample_l: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_hardns, control_persnlty, control_drive, control_output] = params;
        let threshold = f64::from(control_hardns);

        let breakup: f64 = (1.0 - threshold / 2.0) * 3.14159265358979;
        let mut bridgerectifier: f64;
        let mut sqdrive = f64::from(control_persnlty) * 3.0;
        if sqdrive > 1.0 {
            sqdrive *= sqdrive;
        }
        sqdrive = f64::sqrt(sqdrive);
        let mut indrive = f64::from(control_drive) * 3.0;
        if indrive > 1.0 {
            indrive *= indrive;
        }
        indrive *= 1.0 - 0.216 * sqdrive;
        let mut randy: f64;
        let outlevel = f64::from(control_output);
        let hardness: f64 = if threshold < 1.0 {
            1.0 / (1.0 - threshold)
        } else {
            1e+21
        };
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= indrive;
            input_sample_r *= indrive;
            if sqdrive > 0.0 {
                self.b_l[33] = self.b_l[32];
                self.b_l[32] = self.b_l[31];
                self.b_l[31] = self.b_l[30];
                self.b_l[30] = self.b_l[29];
                self.b_l[29] = self.b_l[28];
                self.b_l[28] = self.b_l[27];
                self.b_l[27] = self.b_l[26];
                self.b_l[26] = self.b_l[25];
                self.b_l[25] = self.b_l[24];
                self.b_l[24] = self.b_l[23];
                self.b_l[23] = self.b_l[22];
                self.b_l[22] = self.b_l[21];
                self.b_l[21] = self.b_l[20];
                self.b_l[20] = self.b_l[19];
                self.b_l[19] = self.b_l[18];
                self.b_l[18] = self.b_l[17];
                self.b_l[17] = self.b_l[16];
                self.b_l[16] = self.b_l[15];
                self.b_l[15] = self.b_l[14];
                self.b_l[14] = self.b_l[13];
                self.b_l[13] = self.b_l[12];
                self.b_l[12] = self.b_l[11];
                self.b_l[11] = self.b_l[10];
                self.b_l[10] = self.b_l[9];
                self.b_l[9] = self.b_l[8];
                self.b_l[8] = self.b_l[7];
                self.b_l[7] = self.b_l[6];
                self.b_l[6] = self.b_l[5];
                self.b_l[5] = self.b_l[4];
                self.b_l[4] = self.b_l[3];
                self.b_l[3] = self.b_l[2];
                self.b_l[2] = self.b_l[1];
                self.b_l[1] = self.b_l[0];
                self.b_l[0] = input_sample_l * sqdrive;
                input_sample_l += self.b_l[1]
                    * (0.6128328894220132 + 0.00024011410669522 * f64::abs(self.b_l[1]));
                input_sample_l -= self.b_l[2]
                    * (0.24036380659761222 - 0.00020789518206241 * f64::abs(self.b_l[2]));
                input_sample_l += self.b_l[3]
                    * (0.09104669761717916 + 0.00012829642741548 * f64::abs(self.b_l[3]));
                input_sample_l -= self.b_l[4]
                    * (0.02378290768554025 - 0.0001767364647044 * f64::abs(self.b_l[4]));
                input_sample_l -= self.b_l[5]
                    * (0.02832818490275965 - 0.00013536187747384 * f64::abs(self.b_l[5]));
                input_sample_l += self.b_l[6]
                    * (0.03268797679215937 + 0.00015035126653359 * f64::abs(self.b_l[6]));
                input_sample_l -= self.b_l[7]
                    * (0.04024464202655586 - 0.00015034923056735 * f64::abs(self.b_l[7]));
                input_sample_l += self.b_l[8]
                    * (0.01864890074318696 + 0.00014513281680642 * f64::abs(self.b_l[8]));
                input_sample_l -= self.b_l[9]
                    * (0.01632731954100322 - 0.00015509089075614 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.00318907090555589 - 0.0001478481207655 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.00208573465221869 - 0.00015350520779465 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.00907033901519614 - 0.0001544296415725 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.00199458794148013 - 0.00015595640046297 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.00705979153201755 - 0.00015730069418051 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.00429488975412722 - 0.00015743697943505 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.00497724878704936 - 0.00016014760011861 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.00506059305562353 - 0.00016194824072466 * f64::abs(self.b_l[17]));
                input_sample_l -= self.b_l[18]
                    * (0.00483432223285621 - 0.00016329050124225 * f64::abs(self.b_l[18]));
                input_sample_l -= self.b_l[19]
                    * (0.00495100420886005 - 0.00016297509798749 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.00489319520555115 - 0.00016472839684661 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.00489177657970308 - 0.0001679187586663 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.00487900894707044 - 0.00016755993898534 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.00486234009335561 - 0.00016968157345446 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.00485737490288736 - 0.00017180713324431 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.00484106070563455 - 0.00017251073661092 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.0048321942940841 - 0.00017321683790891 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.0048201359743755 - 0.00017392186866488 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.00480949628051497 - 0.00017569098775602 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.00479992055604049 - 0.00017746046369449 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.00478750757986987 - 0.00017745630047554 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.0047782865118574 - 0.00017958043287604 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.00476906544384494 - 0.00018170456527653 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.00475700712413634 - 0.00018099144598088 * f64::abs(self.b_l[33]));
                self.b_r[33] = self.b_r[32];
                self.b_r[32] = self.b_r[31];
                self.b_r[31] = self.b_r[30];
                self.b_r[30] = self.b_r[29];
                self.b_r[29] = self.b_r[28];
                self.b_r[28] = self.b_r[27];
                self.b_r[27] = self.b_r[26];
                self.b_r[26] = self.b_r[25];
                self.b_r[25] = self.b_r[24];
                self.b_r[24] = self.b_r[23];
                self.b_r[23] = self.b_r[22];
                self.b_r[22] = self.b_r[21];
                self.b_r[21] = self.b_r[20];
                self.b_r[20] = self.b_r[19];
                self.b_r[19] = self.b_r[18];
                self.b_r[18] = self.b_r[17];
                self.b_r[17] = self.b_r[16];
                self.b_r[16] = self.b_r[15];
                self.b_r[15] = self.b_r[14];
                self.b_r[14] = self.b_r[13];
                self.b_r[13] = self.b_r[12];
                self.b_r[12] = self.b_r[11];
                self.b_r[11] = self.b_r[10];
                self.b_r[10] = self.b_r[9];
                self.b_r[9] = self.b_r[8];
                self.b_r[8] = self.b_r[7];
                self.b_r[7] = self.b_r[6];
                self.b_r[6] = self.b_r[5];
                self.b_r[5] = self.b_r[4];
                self.b_r[4] = self.b_r[3];
                self.b_r[3] = self.b_r[2];
                self.b_r[2] = self.b_r[1];
                self.b_r[1] = self.b_r[0];
                self.b_r[0] = input_sample_r * sqdrive;
                input_sample_r += self.b_r[1]
                    * (0.6128328894220132 + 0.00024011410669522 * f64::abs(self.b_r[1]));
                input_sample_r -= self.b_r[2]
                    * (0.24036380659761222 - 0.00020789518206241 * f64::abs(self.b_r[2]));
                input_sample_r += self.b_r[3]
                    * (0.09104669761717916 + 0.00012829642741548 * f64::abs(self.b_r[3]));
                input_sample_r -= self.b_r[4]
                    * (0.02378290768554025 - 0.0001767364647044 * f64::abs(self.b_r[4]));
                input_sample_r -= self.b_r[5]
                    * (0.02832818490275965 - 0.00013536187747384 * f64::abs(self.b_r[5]));
                input_sample_r += self.b_r[6]
                    * (0.03268797679215937 + 0.00015035126653359 * f64::abs(self.b_r[6]));
                input_sample_r -= self.b_r[7]
                    * (0.04024464202655586 - 0.00015034923056735 * f64::abs(self.b_r[7]));
                input_sample_r += self.b_r[8]
                    * (0.01864890074318696 + 0.00014513281680642 * f64::abs(self.b_r[8]));
                input_sample_r -= self.b_r[9]
                    * (0.01632731954100322 - 0.00015509089075614 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.00318907090555589 - 0.0001478481207655 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.00208573465221869 - 0.00015350520779465 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.00907033901519614 - 0.0001544296415725 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.00199458794148013 - 0.00015595640046297 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.00705979153201755 - 0.00015730069418051 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.00429488975412722 - 0.00015743697943505 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.00497724878704936 - 0.00016014760011861 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.00506059305562353 - 0.00016194824072466 * f64::abs(self.b_r[17]));
                input_sample_r -= self.b_r[18]
                    * (0.00483432223285621 - 0.00016329050124225 * f64::abs(self.b_r[18]));
                input_sample_r -= self.b_r[19]
                    * (0.00495100420886005 - 0.00016297509798749 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.00489319520555115 - 0.00016472839684661 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.00489177657970308 - 0.0001679187586663 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.00487900894707044 - 0.00016755993898534 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.00486234009335561 - 0.00016968157345446 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.00485737490288736 - 0.00017180713324431 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.00484106070563455 - 0.00017251073661092 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.0048321942940841 - 0.00017321683790891 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.0048201359743755 - 0.00017392186866488 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.00480949628051497 - 0.00017569098775602 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.00479992055604049 - 0.00017746046369449 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.00478750757986987 - 0.00017745630047554 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.0047782865118574 - 0.00017958043287604 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.00476906544384494 - 0.00018170456527653 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.00475700712413634 - 0.00018099144598088 * f64::abs(self.b_r[33]));
            }
            if f64::abs(input_sample_l) > threshold {
                bridgerectifier = (f64::abs(input_sample_l) - threshold) * hardness;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness;
                if input_sample_l > 0.0 {
                    input_sample_l = bridgerectifier + threshold;
                } else {
                    input_sample_l = -(bridgerectifier + threshold);
                }
            }
            if f64::abs(input_sample_r) > threshold {
                bridgerectifier = (f64::abs(input_sample_r) - threshold) * hardness;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness;
                if input_sample_r > 0.0 {
                    input_sample_r = bridgerectifier + threshold;
                } else {
                    input_sample_r = -(bridgerectifier + threshold);
                }
            }
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.057;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.last_sample_l * randy) * outlevel;
            self.last_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.057;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.last_sample_r * randy) * outlevel;
            self.last_sample_r = input_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
