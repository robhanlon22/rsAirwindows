//! Apicolypse · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Apicolypse",
    "rsapic",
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
        indrive *= 1.0 - 0.008 * sqdrive;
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
                    * (0.09299870608542582 - 9.582362368873e-05 * f64::abs(self.b_l[1]));
                input_sample_l -=
                    self.b_l[2] * (0.1194784771074101 - 4.50089160277e-05 * f64::abs(self.b_l[2]));
                input_sample_l += self.b_l[3]
                    * (0.09071606264761795 + 5.639498984741e-05 * f64::abs(self.b_l[3]));
                input_sample_l -=
                    self.b_l[4] * (0.0856198277083698 - 4.964855606916e-05 * f64::abs(self.b_l[4]));
                input_sample_l += self.b_l[5]
                    * (0.06440549220820363 + 2.428052139507e-05 * f64::abs(self.b_l[5]));
                input_sample_l -=
                    self.b_l[6] * (0.05987991812840746 + 1.0186708229e-06 * f64::abs(self.b_l[6]));
                input_sample_l += self.b_l[7]
                    * (0.03980233135839382 + 3.312430049041e-05 * f64::abs(self.b_l[7]));
                input_sample_l -= self.b_l[8]
                    * (0.03648402630896925 - 2.116186381142e-05 * f64::abs(self.b_l[8]));
                input_sample_l += self.b_l[9]
                    * (0.01826860869525248 + 3.115110025396e-05 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.01723968622495364 - 2.450634121718e-05 * f64::abs(self.b_l[10]));
                input_sample_l += self.b_l[11]
                    * (0.00187588812316724 + 2.838206198968e-05 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.00381796423957237 - 3.155815499462e-05 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.00852092214496733 - 1.702651162392e-05 * f64::abs(self.b_l[13]));
                input_sample_l += self.b_l[14]
                    * (0.00315560292270588 + 2.547861676047e-05 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.01258630914496868 - 4.555319243213e-05 * f64::abs(self.b_l[15]));
                input_sample_l += self.b_l[16]
                    * (0.00536435648963575 + 1.812393657101e-05 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.01272975658159178 - 4.103775306121e-05 * f64::abs(self.b_l[17]));
                input_sample_l += self.b_l[18]
                    * (0.00403818975172755 + 3.764615492871e-05 * f64::abs(self.b_l[18]));
                input_sample_l -= self.b_l[19]
                    * (0.01042617366897483 - 3.605210426041e-05 * f64::abs(self.b_l[19]));
                input_sample_l += self.b_l[20]
                    * (0.00126599583390057 + 4.305458668852e-05 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.00747876207688339 - 3.731207018977e-05 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.00149873689175324 - 5.086601800791e-05 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.00503221309488033 - 3.636086782783e-05 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.00342998224655821 - 4.103091180506e-05 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.00355585977903117 - 3.6989821454e-05 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.00437201792934817 - 2.720235666939e-05 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.00299217874451556 - 4.446954727956e-05 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.00457924652487249 - 3.85906577886e-05 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.00298182934892027 - 2.064710931733e-05 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.00438838441540584 - 5.223008424866e-05 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.00323984218794705 - 3.397987535887e-05 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.00407693981307314 - 3.935772436894e-05 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.00350435348467321 - 5.525463935338e-05 * f64::abs(self.b_l[33]));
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
                    * (0.09299870608542582 - 9.582362368873e-05 * f64::abs(self.b_r[1]));
                input_sample_r -=
                    self.b_r[2] * (0.1194784771074101 - 4.50089160277e-05 * f64::abs(self.b_r[2]));
                input_sample_r += self.b_r[3]
                    * (0.09071606264761795 + 5.639498984741e-05 * f64::abs(self.b_r[3]));
                input_sample_r -=
                    self.b_r[4] * (0.0856198277083698 - 4.964855606916e-05 * f64::abs(self.b_r[4]));
                input_sample_r += self.b_r[5]
                    * (0.06440549220820363 + 2.428052139507e-05 * f64::abs(self.b_r[5]));
                input_sample_r -=
                    self.b_r[6] * (0.05987991812840746 + 1.0186708229e-06 * f64::abs(self.b_r[6]));
                input_sample_r += self.b_r[7]
                    * (0.03980233135839382 + 3.312430049041e-05 * f64::abs(self.b_r[7]));
                input_sample_r -= self.b_r[8]
                    * (0.03648402630896925 - 2.116186381142e-05 * f64::abs(self.b_r[8]));
                input_sample_r += self.b_r[9]
                    * (0.01826860869525248 + 3.115110025396e-05 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.01723968622495364 - 2.450634121718e-05 * f64::abs(self.b_r[10]));
                input_sample_r += self.b_r[11]
                    * (0.00187588812316724 + 2.838206198968e-05 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.00381796423957237 - 3.155815499462e-05 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.00852092214496733 - 1.702651162392e-05 * f64::abs(self.b_r[13]));
                input_sample_r += self.b_r[14]
                    * (0.00315560292270588 + 2.547861676047e-05 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.01258630914496868 - 4.555319243213e-05 * f64::abs(self.b_r[15]));
                input_sample_r += self.b_r[16]
                    * (0.00536435648963575 + 1.812393657101e-05 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.01272975658159178 - 4.103775306121e-05 * f64::abs(self.b_r[17]));
                input_sample_r += self.b_r[18]
                    * (0.00403818975172755 + 3.764615492871e-05 * f64::abs(self.b_r[18]));
                input_sample_r -= self.b_r[19]
                    * (0.01042617366897483 - 3.605210426041e-05 * f64::abs(self.b_r[19]));
                input_sample_r += self.b_r[20]
                    * (0.00126599583390057 + 4.305458668852e-05 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.00747876207688339 - 3.731207018977e-05 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.00149873689175324 - 5.086601800791e-05 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.00503221309488033 - 3.636086782783e-05 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.00342998224655821 - 4.103091180506e-05 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.00355585977903117 - 3.6989821454e-05 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.00437201792934817 - 2.720235666939e-05 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.00299217874451556 - 4.446954727956e-05 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.00457924652487249 - 3.85906577886e-05 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.00298182934892027 - 2.064710931733e-05 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.00438838441540584 - 5.223008424866e-05 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.00323984218794705 - 3.397987535887e-05 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.00407693981307314 - 3.935772436894e-05 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.00350435348467321 - 5.525463935338e-05 * f64::abs(self.b_r[33]));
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
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.033;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.last_sample_l * randy) * outlevel;
            self.last_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.033;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.last_sample_r * randy) * outlevel;
            self.last_sample_r = input_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
