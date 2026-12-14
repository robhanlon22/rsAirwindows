//! Calibre · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Calibre",
    "rsclbr",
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
        let mut sqdrive = f64::from(control_persnlty) * 3.0;
        if sqdrive > 1.0 {
            sqdrive *= sqdrive;
        }
        sqdrive = f64::sqrt(sqdrive);
        let mut indrive = f64::from(control_drive) * 3.0;
        if indrive > 1.0 {
            indrive *= indrive;
        }
        indrive *= 1.0 + 0.1935 * sqdrive;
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
                input_sample_l -= self.b_l[1]
                    * (0.23505923670562212 - 0.00028312859289245 * f64::abs(self.b_l[1]));
                input_sample_l += self.b_l[2]
                    * (0.08188436704577637 - 8.817721351341e-05 * f64::abs(self.b_l[2]));
                input_sample_l -= self.b_l[3]
                    * (0.05075798481700617 - 0.00018817166632483 * f64::abs(self.b_l[3]));
                input_sample_l -= self.b_l[4]
                    * (0.00455811821873093 + 1.922902995296e-05 * f64::abs(self.b_l[4]));
                input_sample_l -= self.b_l[5]
                    * (0.0002761052143366 - 0.00013252525469291 * f64::abs(self.b_l[5]));
                input_sample_l -= self.b_l[6]
                    * (0.03529246280346626 - 2.772989223299e-05 * f64::abs(self.b_l[6]));
                input_sample_l += self.b_l[7]
                    * (0.01784111585586136 + 0.00010230276997291 * f64::abs(self.b_l[7]));
                input_sample_l -= self.b_l[8]
                    * (0.04394950700298298 - 5.910607126944e-05 * f64::abs(self.b_l[8]));
                input_sample_l += self.b_l[9]
                    * (0.01990770780547606 + 7.640328340556e-05 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.04073629569741782 - 7.71232711709e-05 * f64::abs(self.b_l[10]));
                input_sample_l += self.b_l[11]
                    * (0.01349648572795252 + 5.959130575917e-05 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.03191590248003717 - 8.418000575151e-05 * f64::abs(self.b_l[12]));
                input_sample_l += self.b_l[13]
                    * (0.00348795527924766 + 5.489156318238e-05 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.02198496281481767 - 8.471601187581e-05 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.00504771152505089 - 5.525060587917e-05 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.01391075698598491 - 7.929630732607e-05 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.01142762504081717 - 5.967036737742e-05 * f64::abs(self.b_l[17]));
                input_sample_l -= self.b_l[18]
                    * (0.00893541815021255 - 7.535697758141e-05 * f64::abs(self.b_l[18]));
                input_sample_l -= self.b_l[19]
                    * (0.01459704973464936 - 5.969199602841e-05 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.00694755135226282 - 6.930127097865e-05 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.01516695630808575 - 6.365800069826e-05 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.00705917318113651 - 6.497209096539e-05 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.01420501209177591 - 6.555654576113e-05 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.00815905656808701 - 6.105622534761e-05 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.01274326525552961 - 6.542652857017e-05 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.00937146927845488 - 6.051267868722e-05 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.01146573981165209 - 6.381511607749e-05 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.01021294359409007 - 5.930397856398e-05 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.01065217095323532 - 6.371505438319e-05 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.01058751196699751 - 6.042857480233e-05 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.01026557827762401 - 6.007776163871e-05 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.01060929183604604 - 6.114703012726e-05 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.01014533525058528 - 5.963567932887e-05 * f64::abs(self.b_l[33]));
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
                input_sample_r -= self.b_r[1]
                    * (0.23505923670562212 - 0.00028312859289245 * f64::abs(self.b_r[1]));
                input_sample_r += self.b_r[2]
                    * (0.08188436704577637 - 8.817721351341e-05 * f64::abs(self.b_r[2]));
                input_sample_r -= self.b_r[3]
                    * (0.05075798481700617 - 0.00018817166632483 * f64::abs(self.b_r[3]));
                input_sample_r -= self.b_r[4]
                    * (0.00455811821873093 + 1.922902995296e-05 * f64::abs(self.b_r[4]));
                input_sample_r -= self.b_r[5]
                    * (0.0002761052143366 - 0.00013252525469291 * f64::abs(self.b_r[5]));
                input_sample_r -= self.b_r[6]
                    * (0.03529246280346626 - 2.772989223299e-05 * f64::abs(self.b_r[6]));
                input_sample_r += self.b_r[7]
                    * (0.01784111585586136 + 0.00010230276997291 * f64::abs(self.b_r[7]));
                input_sample_r -= self.b_r[8]
                    * (0.04394950700298298 - 5.910607126944e-05 * f64::abs(self.b_r[8]));
                input_sample_r += self.b_r[9]
                    * (0.01990770780547606 + 7.640328340556e-05 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.04073629569741782 - 7.71232711709e-05 * f64::abs(self.b_r[10]));
                input_sample_r += self.b_r[11]
                    * (0.01349648572795252 + 5.959130575917e-05 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.03191590248003717 - 8.418000575151e-05 * f64::abs(self.b_r[12]));
                input_sample_r += self.b_r[13]
                    * (0.00348795527924766 + 5.489156318238e-05 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.02198496281481767 - 8.471601187581e-05 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.00504771152505089 - 5.525060587917e-05 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.01391075698598491 - 7.929630732607e-05 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.01142762504081717 - 5.967036737742e-05 * f64::abs(self.b_r[17]));
                input_sample_r -= self.b_r[18]
                    * (0.00893541815021255 - 7.535697758141e-05 * f64::abs(self.b_r[18]));
                input_sample_r -= self.b_r[19]
                    * (0.01459704973464936 - 5.969199602841e-05 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.00694755135226282 - 6.930127097865e-05 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.01516695630808575 - 6.365800069826e-05 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.00705917318113651 - 6.497209096539e-05 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.01420501209177591 - 6.555654576113e-05 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.00815905656808701 - 6.105622534761e-05 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.01274326525552961 - 6.542652857017e-05 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.00937146927845488 - 6.051267868722e-05 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.01146573981165209 - 6.381511607749e-05 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.01021294359409007 - 5.930397856398e-05 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.01065217095323532 - 6.371505438319e-05 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.01058751196699751 - 6.042857480233e-05 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.01026557827762401 - 6.007776163871e-05 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.01060929183604604 - 6.114703012726e-05 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.01014533525058528 - 5.963567932887e-05 * f64::abs(self.b_r[33]));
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
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.042;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.last_sample_l * randy) * outlevel;
            self.last_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.042;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.last_sample_r * randy) * outlevel;
            self.last_sample_r = input_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
