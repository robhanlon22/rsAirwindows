//! Precious · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Precious",
    "rsprec",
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
        indrive *= 1.0 - 0.2095 * sqdrive;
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
                input_sample_l +=
                    self.b_l[1] * (0.5918844027455189 - 8.361469668405e-05 * f64::abs(self.b_l[1]));
                input_sample_l -= self.b_l[2]
                    * (0.24439750948076133 + 2.651678396848e-05 * f64::abs(self.b_l[2]));
                input_sample_l +=
                    self.b_l[3] * (0.1410987610320562 - 8.40487181372e-06 * f64::abs(self.b_l[3]));
                input_sample_l -= self.b_l[4]
                    * (0.10053507128157971 + 1.768100964598e-05 * f64::abs(self.b_l[4]));
                input_sample_l +=
                    self.b_l[5] * (0.05859287880626238 - 3.61398065989e-06 * f64::abs(self.b_l[5]));
                input_sample_l -=
                    self.b_l[6] * (0.0433740688982366 + 7.35941182117e-06 * f64::abs(self.b_l[6]));
                input_sample_l +=
                    self.b_l[7] * (0.01589900680531097 + 2.07347387987e-06 * f64::abs(self.b_l[7]));
                input_sample_l -=
                    self.b_l[8] * (0.01087234854973281 + 7.32123412029e-06 * f64::abs(self.b_l[8]));
                input_sample_l -=
                    self.b_l[9] * (0.00845782429679176 - 1.33058605071e-06 * f64::abs(self.b_l[9]));
                input_sample_l += self.b_l[10]
                    * (0.00662278586618295 - 4.24594730611e-06 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.02000592193760155 + 6.32896879068e-06 * f64::abs(self.b_l[11]));
                input_sample_l += self.b_l[12]
                    * (0.01321157777167565 - 1.42117159257e-05 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.02249955362988238 + 1.63937127317e-06 * f64::abs(self.b_l[13]));
                input_sample_l += self.b_l[14]
                    * (0.01196492077581504 - 5.35385220676e-06 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.01905917427000097 + 1.2167288203e-06 * f64::abs(self.b_l[15]));
                input_sample_l += self.b_l[16]
                    * (0.00761909482108073 - 3.26242895115e-06 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.01362744780256239 + 3.59274216003e-06 * f64::abs(self.b_l[17]));
                input_sample_l += self.b_l[18]
                    * (0.00200183122683721 - 8.9207452791e-07 * f64::abs(self.b_l[18]));
                input_sample_l -= self.b_l[19]
                    * (0.00833042637239315 + 9.46767677294e-06 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.00258481175207224 - 8.7429351464e-07 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.00459744479712244 - 4.9519758701e-07 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.0053427703099382 + 3.97547847155e-06 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.00272332919605675 + 4.0077229097e-07 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.00637243782359372 - 1.39419072176e-06 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.00233001590327504 + 4.20129915747e-06 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.00623296727793041 + 1.9010664856e-07 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.00276177096376805 + 5.80301901385e-06 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.00559184754866264 + 8.0597287792e-07 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.00343180144395919 - 2.43701142085e-06 * f64::abs(self.b_l[29]));
                input_sample_l -=
                    self.b_l[30] * (0.00493325428861701 + 3.009857409e-06 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.00396140827680823 - 5.1459681789e-07 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.00448497879902493 + 7.44412841743e-06 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.00425146888772076 - 8.2346016542e-07 * f64::abs(self.b_l[33]));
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
                input_sample_r +=
                    self.b_r[1] * (0.5918844027455189 - 8.361469668405e-05 * f64::abs(self.b_r[1]));
                input_sample_r -= self.b_r[2]
                    * (0.24439750948076133 + 2.651678396848e-05 * f64::abs(self.b_r[2]));
                input_sample_r +=
                    self.b_r[3] * (0.1410987610320562 - 8.40487181372e-06 * f64::abs(self.b_r[3]));
                input_sample_r -= self.b_r[4]
                    * (0.10053507128157971 + 1.768100964598e-05 * f64::abs(self.b_r[4]));
                input_sample_r +=
                    self.b_r[5] * (0.05859287880626238 - 3.61398065989e-06 * f64::abs(self.b_r[5]));
                input_sample_r -=
                    self.b_r[6] * (0.0433740688982366 + 7.35941182117e-06 * f64::abs(self.b_r[6]));
                input_sample_r +=
                    self.b_r[7] * (0.01589900680531097 + 2.07347387987e-06 * f64::abs(self.b_r[7]));
                input_sample_r -=
                    self.b_r[8] * (0.01087234854973281 + 7.32123412029e-06 * f64::abs(self.b_r[8]));
                input_sample_r -=
                    self.b_r[9] * (0.00845782429679176 - 1.33058605071e-06 * f64::abs(self.b_r[9]));
                input_sample_r += self.b_r[10]
                    * (0.00662278586618295 - 4.24594730611e-06 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.02000592193760155 + 6.32896879068e-06 * f64::abs(self.b_r[11]));
                input_sample_r += self.b_r[12]
                    * (0.01321157777167565 - 1.42117159257e-05 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.02249955362988238 + 1.63937127317e-06 * f64::abs(self.b_r[13]));
                input_sample_r += self.b_r[14]
                    * (0.01196492077581504 - 5.35385220676e-06 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.01905917427000097 + 1.2167288203e-06 * f64::abs(self.b_r[15]));
                input_sample_r += self.b_r[16]
                    * (0.00761909482108073 - 3.26242895115e-06 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.01362744780256239 + 3.59274216003e-06 * f64::abs(self.b_r[17]));
                input_sample_r += self.b_r[18]
                    * (0.00200183122683721 - 8.9207452791e-07 * f64::abs(self.b_r[18]));
                input_sample_r -= self.b_r[19]
                    * (0.00833042637239315 + 9.46767677294e-06 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.00258481175207224 - 8.7429351464e-07 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.00459744479712244 - 4.9519758701e-07 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.0053427703099382 + 3.97547847155e-06 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.00272332919605675 + 4.0077229097e-07 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.00637243782359372 - 1.39419072176e-06 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.00233001590327504 + 4.20129915747e-06 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.00623296727793041 + 1.9010664856e-07 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.00276177096376805 + 5.80301901385e-06 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.00559184754866264 + 8.0597287792e-07 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.00343180144395919 - 2.43701142085e-06 * f64::abs(self.b_r[29]));
                input_sample_r -=
                    self.b_r[30] * (0.00493325428861701 + 3.009857409e-06 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.00396140827680823 - 5.1459681789e-07 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.00448497879902493 + 7.44412841743e-06 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.00425146888772076 - 8.2346016542e-07 * f64::abs(self.b_r[33]));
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
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.017;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.last_sample_l * randy) * outlevel;
            self.last_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.017;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.last_sample_r * randy) * outlevel;
            self.last_sample_r = input_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
