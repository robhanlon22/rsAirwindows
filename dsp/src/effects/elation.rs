//! Elation · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Elation",
    "rselat",
    &[
        Parameter::new("Dry/Wet", 1.0),
        Parameter::new("Persnlty", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Drive", 0.3333333).linear(0.0, 3.0),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    comp_al: f64,
    comp_bl: f64,
    comp_cl: f64,
    comp_dl: f64,
    previous_l: f64,
    previous_bl: f64,
    comp_ar: f64,
    comp_br: f64,
    comp_cr: f64,
    comp_dr: f64,
    previous_r: f64,
    previous_br: f64,
    flip: bool,
    b_r: [f64; 35],
    last_sample_r: f64,
    b_l: [f64; 35],
    last_sample_l: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            comp_al: 1.0,
            comp_bl: 1.0,
            comp_cl: 1.0,
            comp_dl: 1.0,
            previous_l: 0.0,
            previous_bl: 0.0,
            comp_ar: 1.0,
            comp_br: 1.0,
            comp_cr: 1.0,
            comp_dr: 1.0,
            previous_r: 0.0,
            previous_br: 0.0,
            flip: false,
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
        let &[control_dry_wet, control_persnlty, control_drive, control_output] = params;
        let wet = f64::from(control_dry_wet);
        let mut sqdrive = f64::from(control_persnlty) * 3.0;
        if sqdrive > 1.0 {
            sqdrive *= sqdrive;
        }
        sqdrive = f64::sqrt(sqdrive);
        let mut indrive = f64::from(control_drive) * 3.0;
        let compthreshold: f64 = (6.0 - indrive) / 6.0;
        let recoveryspd: f64 = indrive / 32.0;
        if indrive > 1.0 {
            indrive *= indrive;
        }
        indrive *= 1.0 + 0.226 * sqdrive;
        let mut randy: f64;
        let outlevel = f64::from(control_output);
        let mut thresh_sample: f64;
        let mut ab_sample: f64;
        let mut output_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= indrive;
            input_sample_r *= indrive;
            ab_sample = f64::abs(input_sample_l);
            if ab_sample > self.previous_l {
                thresh_sample = self.previous_l;
            } else {
                thresh_sample = ab_sample;
            }
            if thresh_sample > 2.0 {
                self.comp_al = (self.comp_al + 1.0 / thresh_sample) / 2.0;
                self.comp_bl = (self.comp_bl + 1.0 / thresh_sample) / 2.0;
            }
            if self.flip {
                input_sample_l *= self.comp_al;
                thresh_sample *= self.comp_al;
                if thresh_sample > compthreshold {
                    self.comp_al =
                        (self.comp_al + self.comp_al + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_al < 1.0 {
                    self.comp_al += f64::powf((1.0 - self.comp_al) * recoveryspd, 7.0);
                }
            } else {
                input_sample_l *= self.comp_bl;
                thresh_sample *= self.comp_bl;
                if thresh_sample > compthreshold {
                    self.comp_bl =
                        (self.comp_bl + self.comp_bl + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_bl < 1.0 {
                    self.comp_bl += f64::powf((1.0 - self.comp_bl) * recoveryspd, 7.0);
                }
            }
            self.previous_l = ab_sample;
            ab_sample = f64::abs(input_sample_r);
            if ab_sample > self.previous_r {
                thresh_sample = self.previous_r;
            } else {
                thresh_sample = ab_sample;
            }
            if thresh_sample > 2.0 {
                self.comp_ar = (self.comp_ar + 1.0 / thresh_sample) / 2.0;
                self.comp_br = (self.comp_br + 1.0 / thresh_sample) / 2.0;
            }
            if self.flip {
                input_sample_r *= self.comp_ar;
                thresh_sample *= self.comp_ar;
                if thresh_sample > compthreshold {
                    self.comp_ar =
                        (self.comp_ar + self.comp_ar + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_ar < 1.0 {
                    self.comp_ar += f64::powf((1.0 - self.comp_ar) * recoveryspd, 7.0);
                }
            } else {
                input_sample_r *= self.comp_br;
                thresh_sample *= self.comp_br;
                if thresh_sample > compthreshold {
                    self.comp_br =
                        (self.comp_br + self.comp_br + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_br < 1.0 {
                    self.comp_br += f64::powf((1.0 - self.comp_br) * recoveryspd, 7.0);
                }
            }
            self.previous_r = ab_sample;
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
                input_sample_l -=
                    self.b_l[1] * (0.258679353586565 - 0.00045755657070112 * f64::abs(self.b_l[1]));
                input_sample_l += self.b_l[2]
                    * (0.11509367290253694 - 0.00017494270657228 * f64::abs(self.b_l[2]));
                input_sample_l -= self.b_l[3]
                    * (0.06709853575891785 - 0.00058913102597723 * f64::abs(self.b_l[3]));
                input_sample_l += self.b_l[4]
                    * (0.01871006356851681 - 3.387358004645e-05 * f64::abs(self.b_l[4]));
                input_sample_l -= self.b_l[5]
                    * (0.00794797957360465 - 0.00044224784691203 * f64::abs(self.b_l[5]));
                input_sample_l -=
                    self.b_l[6] * (0.0195692181739422 - 6.718936750076e-05 * f64::abs(self.b_l[6]));
                input_sample_l += self.b_l[7]
                    * (0.01682120257195205 + 0.0003285744629223 * f64::abs(self.b_l[7]));
                input_sample_l -= self.b_l[8]
                    * (0.03401069039824205 - 0.00013634182872897 * f64::abs(self.b_l[8]));
                input_sample_l += self.b_l[9]
                    * (0.02369950268232634 + 0.00023112685751657 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.03477071178117132 - 0.000180297922316 * f64::abs(self.b_l[10]));
                input_sample_l += self.b_l[11]
                    * (0.02024369717958201 + 0.00017337813374202 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.02819087729102172 - 0.0002143853866542 * f64::abs(self.b_l[12]));
                input_sample_l += self.b_l[13]
                    * (0.01147946743141303 + 0.00014424066034649 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.01894777011468867 - 0.00021549146262408 * f64::abs(self.b_l[14]));
                input_sample_l += self.b_l[15]
                    * (0.00301370330346873 + 0.00013527460148394 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.01067147835815486 - 0.00020960689910868 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.00402715397506384 - 0.0001442158271247 * f64::abs(self.b_l[17]));
                input_sample_l -= self.b_l[18]
                    * (0.00502221703392005 - 0.00019805767015024 * f64::abs(self.b_l[18]));
                input_sample_l -= self.b_l[19]
                    * (0.00808788533308497 - 0.00016095444141931 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.00232696588842683 - 0.00018384470981829 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.00943950821324531 - 0.00017098987347593 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.00193709517200834 - 0.00018151995939591 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.00899713952612659 - 0.00017385835059948 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.00280584331659089 - 0.0001774216416247 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.0078038100195497 - 0.00018002500755708 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.00400370310490333 - 0.00017471691087957 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.00661527728186928 - 0.00018137323370347 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.00496545526864518 - 0.00017681872601767 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.00580728820997532 - 0.0001818622038979 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.00549309984725666 - 0.00017722985399075 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.00542194777529239 - 0.00018486900185338 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.00565992080998939 - 0.00018005824393118 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.00532121562846656 - 0.00018643189636216 * f64::abs(self.b_l[33]));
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
                input_sample_r -=
                    self.b_r[1] * (0.258679353586565 - 0.00045755657070112 * f64::abs(self.b_r[1]));
                input_sample_r += self.b_r[2]
                    * (0.11509367290253694 - 0.00017494270657228 * f64::abs(self.b_r[2]));
                input_sample_r -= self.b_r[3]
                    * (0.06709853575891785 - 0.00058913102597723 * f64::abs(self.b_r[3]));
                input_sample_r += self.b_r[4]
                    * (0.01871006356851681 - 3.387358004645e-05 * f64::abs(self.b_r[4]));
                input_sample_r -= self.b_r[5]
                    * (0.00794797957360465 - 0.00044224784691203 * f64::abs(self.b_r[5]));
                input_sample_r -=
                    self.b_r[6] * (0.0195692181739422 - 6.718936750076e-05 * f64::abs(self.b_r[6]));
                input_sample_r += self.b_r[7]
                    * (0.01682120257195205 + 0.0003285744629223 * f64::abs(self.b_r[7]));
                input_sample_r -= self.b_r[8]
                    * (0.03401069039824205 - 0.00013634182872897 * f64::abs(self.b_r[8]));
                input_sample_r += self.b_r[9]
                    * (0.02369950268232634 + 0.00023112685751657 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.03477071178117132 - 0.000180297922316 * f64::abs(self.b_r[10]));
                input_sample_r += self.b_r[11]
                    * (0.02024369717958201 + 0.00017337813374202 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.02819087729102172 - 0.0002143853866542 * f64::abs(self.b_r[12]));
                input_sample_r += self.b_r[13]
                    * (0.01147946743141303 + 0.00014424066034649 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.01894777011468867 - 0.00021549146262408 * f64::abs(self.b_r[14]));
                input_sample_r += self.b_r[15]
                    * (0.00301370330346873 + 0.00013527460148394 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.01067147835815486 - 0.00020960689910868 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.00402715397506384 - 0.0001442158271247 * f64::abs(self.b_r[17]));
                input_sample_r -= self.b_r[18]
                    * (0.00502221703392005 - 0.00019805767015024 * f64::abs(self.b_r[18]));
                input_sample_r -= self.b_r[19]
                    * (0.00808788533308497 - 0.00016095444141931 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.00232696588842683 - 0.00018384470981829 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.00943950821324531 - 0.00017098987347593 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.00193709517200834 - 0.00018151995939591 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.00899713952612659 - 0.00017385835059948 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.00280584331659089 - 0.0001774216416247 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.0078038100195497 - 0.00018002500755708 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.00400370310490333 - 0.00017471691087957 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.00661527728186928 - 0.00018137323370347 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.00496545526864518 - 0.00017681872601767 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.00580728820997532 - 0.0001818622038979 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.00549309984725666 - 0.00017722985399075 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.00542194777529239 - 0.00018486900185338 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.00565992080998939 - 0.00018005824393118 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.00532121562846656 - 0.00018643189636216 * f64::abs(self.b_r[33]));
            }
            ab_sample = f64::abs(input_sample_l);
            if ab_sample > self.previous_bl {
                thresh_sample = self.previous_bl;
            } else {
                thresh_sample = ab_sample;
            }
            if thresh_sample > 2.0 {
                self.comp_cl = (self.comp_cl + 1.0 / thresh_sample) / 2.0;
                self.comp_dl = (self.comp_dl + 1.0 / thresh_sample) / 2.0;
            }
            if self.flip {
                input_sample_l *= self.comp_cl;
                thresh_sample *= self.comp_cl;
                if thresh_sample > compthreshold {
                    self.comp_cl =
                        (self.comp_cl + self.comp_cl + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_cl < 1.0 {
                    self.comp_cl += f64::powf((1.0 - self.comp_cl) * recoveryspd, 7.0);
                }
            } else {
                input_sample_l *= self.comp_dl;
                thresh_sample *= self.comp_dl;
                if thresh_sample > compthreshold {
                    self.comp_dl =
                        (self.comp_dl + self.comp_dl + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_dl < 1.0 {
                    self.comp_dl += f64::powf((1.0 - self.comp_dl) * recoveryspd, 7.0);
                }
            }
            self.previous_bl = ab_sample;
            ab_sample = f64::abs(input_sample_r);
            if ab_sample > self.previous_br {
                thresh_sample = self.previous_br;
            } else {
                thresh_sample = ab_sample;
            }
            if thresh_sample > 2.0 {
                self.comp_cr = (self.comp_cr + 1.0 / thresh_sample) / 2.0;
                self.comp_dr = (self.comp_dr + 1.0 / thresh_sample) / 2.0;
            }
            if self.flip {
                input_sample_r *= self.comp_cr;
                thresh_sample *= self.comp_cr;
                if thresh_sample > compthreshold {
                    self.comp_cr =
                        (self.comp_cr + self.comp_cr + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_cr < 1.0 {
                    self.comp_cr += f64::powf((1.0 - self.comp_cr) * recoveryspd, 7.0);
                }
            } else {
                input_sample_r *= self.comp_dr;
                thresh_sample *= self.comp_dr;
                if thresh_sample > compthreshold {
                    self.comp_dr =
                        (self.comp_dr + self.comp_dr + compthreshold / thresh_sample) / 3.0;
                } else if self.comp_dr < 1.0 {
                    self.comp_dr += f64::powf((1.0 - self.comp_dr) * recoveryspd, 7.0);
                }
            }
            self.previous_br = ab_sample;
            self.flip = !self.flip;
            randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.054;
            output_sample = ((input_sample_l * (1.0 - randy) + self.last_sample_l * randy) * wet
                + dry_sample_l * (1.0 - wet))
                * outlevel;
            self.last_sample_l = input_sample_l;
            input_sample_l = output_sample;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.054;
            output_sample = ((input_sample_r * (1.0 - randy) + self.last_sample_r * randy) * wet
                + dry_sample_r * (1.0 - wet))
                * outlevel;
            self.last_sample_r = input_sample_r;
            input_sample_r = output_sample;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
