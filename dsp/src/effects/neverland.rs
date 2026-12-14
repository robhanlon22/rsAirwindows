//! Neverland · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Neverland",
    "rsneve",
    &[
        Parameter::new("Hardns", 0.74),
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
        let mut sqdrive = f64::from(control_persnlty) * 3.0 * 0.788;
        if sqdrive > 1.0 {
            sqdrive *= sqdrive;
        }
        sqdrive = f64::sqrt(sqdrive);
        let mut indrive = f64::from(control_drive) * 3.0;
        if indrive > 1.0 {
            indrive *= indrive;
        }
        indrive /= 1.0 + 0.2 * sqdrive;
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
                    * (0.2064160269316795 - 0.00078952185394898 * f64::abs(self.b_l[1]));
                input_sample_l -= self.b_l[2]
                    * (0.07601816702459827 + 0.00022786334179951 * f64::abs(self.b_l[2]));
                input_sample_l += self.b_l[3]
                    * (0.03929765560019285 - 0.00054517993246352 * f64::abs(self.b_l[3]));
                input_sample_l += self.b_l[4]
                    * (0.00298333157711103 - 0.00033083756545638 * f64::abs(self.b_l[4]));
                input_sample_l -= self.b_l[5]
                    * (0.0072400628230461 + 0.00045483683460812 * f64::abs(self.b_l[5]));
                input_sample_l += self.b_l[6]
                    * (0.03073108963506036 - 0.00038190060537423 * f64::abs(self.b_l[6]));
                input_sample_l -= self.b_l[7]
                    * (0.02332434692533051 + 0.00040347288688932 * f64::abs(self.b_l[7]));
                input_sample_l += self.b_l[8]
                    * (0.03792606869061214 - 0.00039673687335892 * f64::abs(self.b_l[8]));
                input_sample_l -= self.b_l[9]
                    * (0.02437059376675688 + 0.00037221210539535 * f64::abs(self.b_l[9]));
                input_sample_l += self.b_l[10]
                    * (0.03416764311979521 - 0.00040314850796953 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.01761669868102127 + 0.00035989484330131 * f64::abs(self.b_l[11]));
                input_sample_l += self.b_l[12]
                    * (0.02538237753523052 - 0.00040149119125394 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.00770737340728377 + 0.00035462118723555 * f64::abs(self.b_l[13]));
                input_sample_l += self.b_l[14]
                    * (0.01580706228482803 - 0.00037563141307594 * f64::abs(self.b_l[14]));
                input_sample_l += self.b_l[15]
                    * (0.00055119240005586 - 0.00035409299268971 * f64::abs(self.b_l[15]));
                input_sample_l += self.b_l[16]
                    * (0.00818552143438768 - 0.0003650766104218 * f64::abs(self.b_l[16]));
                input_sample_l += self.b_l[17]
                    * (0.00661842703548304 - 0.00034550528559056 * f64::abs(self.b_l[17]));
                input_sample_l += self.b_l[18]
                    * (0.00362447476272098 - 0.0003555301276124 * f64::abs(self.b_l[18]));
                input_sample_l += self.b_l[19]
                    * (0.00957098027225745 - 0.00034091691045338 * f64::abs(self.b_l[19]));
                input_sample_l += self.b_l[20]
                    * (0.0019362177401666 - 0.00034554529131668 * f64::abs(self.b_l[20]));
                input_sample_l += self.b_l[21]
                    * (0.01005433027357935 - 0.00033878223153845 * f64::abs(self.b_l[21]));
                input_sample_l += self.b_l[22]
                    * (0.00221712428802004 - 0.00033481410137711 * f64::abs(self.b_l[22]));
                input_sample_l += self.b_l[23]
                    * (0.00911255639207995 - 0.00033263425232666 * f64::abs(self.b_l[23]));
                input_sample_l += self.b_l[24]
                    * (0.00339667169034909 - 0.0003263442803843 * f64::abs(self.b_l[24]));
                input_sample_l += self.b_l[25]
                    * (0.00774096948249924 - 0.00032599868802996 * f64::abs(self.b_l[25]));
                input_sample_l += self.b_l[26]
                    * (0.00463907626773794 - 0.00032131993173361 * f64::abs(self.b_l[26]));
                input_sample_l += self.b_l[27]
                    * (0.00658222997260378 - 0.00032014977430211 * f64::abs(self.b_l[27]));
                input_sample_l += self.b_l[28]
                    * (0.00550347079924993 - 0.00031557153256653 * f64::abs(self.b_l[28]));
                input_sample_l += self.b_l[29]
                    * (0.00588754981375325 - 0.00032041307242303 * f64::abs(self.b_l[29]));
                input_sample_l += self.b_l[30]
                    * (0.00590293898419892 - 0.00030457857428714 * f64::abs(self.b_l[30]));
                input_sample_l += self.b_l[31]
                    * (0.005589520104418 - 0.00030448053548086 * f64::abs(self.b_l[31]));
                input_sample_l += self.b_l[32]
                    * (0.00598183557634295 - 0.00030715064323181 * f64::abs(self.b_l[32]));
                input_sample_l += self.b_l[33]
                    * (0.00555223929714115 - 0.00030319367948553 * f64::abs(self.b_l[33]));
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
                    * (0.2064160269316795 - 0.00078952185394898 * f64::abs(self.b_r[1]));
                input_sample_r -= self.b_r[2]
                    * (0.07601816702459827 + 0.00022786334179951 * f64::abs(self.b_r[2]));
                input_sample_r += self.b_r[3]
                    * (0.03929765560019285 - 0.00054517993246352 * f64::abs(self.b_r[3]));
                input_sample_r += self.b_r[4]
                    * (0.00298333157711103 - 0.00033083756545638 * f64::abs(self.b_r[4]));
                input_sample_r -= self.b_r[5]
                    * (0.0072400628230461 + 0.00045483683460812 * f64::abs(self.b_r[5]));
                input_sample_r += self.b_r[6]
                    * (0.03073108963506036 - 0.00038190060537423 * f64::abs(self.b_r[6]));
                input_sample_r -= self.b_r[7]
                    * (0.02332434692533051 + 0.00040347288688932 * f64::abs(self.b_r[7]));
                input_sample_r += self.b_r[8]
                    * (0.03792606869061214 - 0.00039673687335892 * f64::abs(self.b_r[8]));
                input_sample_r -= self.b_r[9]
                    * (0.02437059376675688 + 0.00037221210539535 * f64::abs(self.b_r[9]));
                input_sample_r += self.b_r[10]
                    * (0.03416764311979521 - 0.00040314850796953 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.01761669868102127 + 0.00035989484330131 * f64::abs(self.b_r[11]));
                input_sample_r += self.b_r[12]
                    * (0.02538237753523052 - 0.00040149119125394 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.00770737340728377 + 0.00035462118723555 * f64::abs(self.b_r[13]));
                input_sample_r += self.b_r[14]
                    * (0.01580706228482803 - 0.00037563141307594 * f64::abs(self.b_r[14]));
                input_sample_r += self.b_r[15]
                    * (0.00055119240005586 - 0.00035409299268971 * f64::abs(self.b_r[15]));
                input_sample_r += self.b_r[16]
                    * (0.00818552143438768 - 0.0003650766104218 * f64::abs(self.b_r[16]));
                input_sample_r += self.b_r[17]
                    * (0.00661842703548304 - 0.00034550528559056 * f64::abs(self.b_r[17]));
                input_sample_r += self.b_r[18]
                    * (0.00362447476272098 - 0.0003555301276124 * f64::abs(self.b_r[18]));
                input_sample_r += self.b_r[19]
                    * (0.00957098027225745 - 0.00034091691045338 * f64::abs(self.b_r[19]));
                input_sample_r += self.b_r[20]
                    * (0.0019362177401666 - 0.00034554529131668 * f64::abs(self.b_r[20]));
                input_sample_r += self.b_r[21]
                    * (0.01005433027357935 - 0.00033878223153845 * f64::abs(self.b_r[21]));
                input_sample_r += self.b_r[22]
                    * (0.00221712428802004 - 0.00033481410137711 * f64::abs(self.b_r[22]));
                input_sample_r += self.b_r[23]
                    * (0.00911255639207995 - 0.00033263425232666 * f64::abs(self.b_r[23]));
                input_sample_r += self.b_r[24]
                    * (0.00339667169034909 - 0.0003263442803843 * f64::abs(self.b_r[24]));
                input_sample_r += self.b_r[25]
                    * (0.00774096948249924 - 0.00032599868802996 * f64::abs(self.b_r[25]));
                input_sample_r += self.b_r[26]
                    * (0.00463907626773794 - 0.00032131993173361 * f64::abs(self.b_r[26]));
                input_sample_r += self.b_r[27]
                    * (0.00658222997260378 - 0.00032014977430211 * f64::abs(self.b_r[27]));
                input_sample_r += self.b_r[28]
                    * (0.00550347079924993 - 0.00031557153256653 * f64::abs(self.b_r[28]));
                input_sample_r += self.b_r[29]
                    * (0.00588754981375325 - 0.00032041307242303 * f64::abs(self.b_r[29]));
                input_sample_r += self.b_r[30]
                    * (0.00590293898419892 - 0.00030457857428714 * f64::abs(self.b_r[30]));
                input_sample_r += self.b_r[31]
                    * (0.005589520104418 - 0.00030448053548086 * f64::abs(self.b_r[31]));
                input_sample_r += self.b_r[32]
                    * (0.00598183557634295 - 0.00030715064323181 * f64::abs(self.b_r[32]));
                input_sample_r += self.b_r[33]
                    * (0.00555223929714115 - 0.00030319367948553 * f64::abs(self.b_r[33]));
            }
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.034;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.last_sample_l * randy) * outlevel;
            self.last_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.034;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.last_sample_r * randy) * outlevel;
            self.last_sample_r = input_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
