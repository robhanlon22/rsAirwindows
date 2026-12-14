//! ChromeOxide · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChromeOxide",
    "rscroy",
    &[Parameter::new("Intense", 0.5), Parameter::new("Bias", 0.5)],
);

#[derive(Debug, Default)]
struct State {
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_cl: f64,
    iir_sample_dl: f64,
    second_sample_l: f64,
    third_sample_l: f64,
    fourth_sample_l: f64,
    fifth_sample_l: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    second_sample_r: f64,
    third_sample_r: f64,
    fourth_sample_r: f64,
    fifth_sample_r: f64,
    flip: bool,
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
        let &[control_intense, control_bias] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut bass_sample_l: f64;
        let mut bass_sample_r: f64;
        let mut randy: f64;
        let mut bias = f64::from(control_bias) / 1.31578947368421;
        let intensity: f64 = 0.9 + f64::powf(f64::from(control_intense), 2.0);
        let iir_amount = f64::powf(1.0 - intensity / (10.0 + bias * 4.0), 2.0) / overallscale;
        let mut bridgerectifier: f64;
        let mut treble_gain_trim: f64 = 1.0;
        let mut indrive: f64 = 1.0;
        let density_a: f64 = intensity * 80.0 + 1.0;
        let mut noise: f64 = intensity / (1.0 + bias);
        let mut bass_gain_trim: f64 = 1.0;
        let mut glitch: f64 = 0.0;
        bias *= overallscale;
        noise *= overallscale;
        if intensity > 1.0 {
            glitch = intensity - 1.0;
            indrive = intensity * intensity;
            bass_gain_trim /= intensity * intensity;
            treble_gain_trim = (intensity + 1.0) / 2.0;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= indrive;
            input_sample_r *= indrive;
            bass_sample_l = input_sample_l;
            bass_sample_r = input_sample_r;
            if self.flip {
                self.iir_sample_al =
                    self.iir_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_ar =
                    self.iir_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_l -= self.iir_sample_al;
                input_sample_r -= self.iir_sample_ar;
            } else {
                self.iir_sample_bl =
                    self.iir_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_br =
                    self.iir_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_l -= self.iir_sample_bl;
                input_sample_r -= self.iir_sample_br;
            }
            bass_sample_l -= input_sample_l
                * (f64::abs(input_sample_l) * glitch)
                * (f64::abs(input_sample_l) * glitch);
            bass_sample_r -= input_sample_r
                * (f64::abs(input_sample_r) * glitch)
                * (f64::abs(input_sample_r) * glitch);
            if self.flip {
                self.iir_sample_cl =
                    self.iir_sample_cl * (1.0 - iir_amount) + bass_sample_l * iir_amount;
                self.iir_sample_cr =
                    self.iir_sample_cr * (1.0 - iir_amount) + bass_sample_r * iir_amount;
                bass_sample_l = self.iir_sample_cl;
                bass_sample_r = self.iir_sample_cr;
            } else {
                self.iir_sample_dl =
                    self.iir_sample_dl * (1.0 - iir_amount) + bass_sample_l * iir_amount;
                self.iir_sample_dr =
                    self.iir_sample_dr * (1.0 - iir_amount) + bass_sample_r * iir_amount;
                bass_sample_l = self.iir_sample_dl;
                bass_sample_r = self.iir_sample_dr;
            }
            self.flip = !self.flip;
            bridgerectifier = input_sample_l;
            randy = bias + f64::from(self.noise.left) / crate::noise::UINT_MAX * noise;
            if (0.0..1.0).contains(&randy) {
                bridgerectifier = input_sample_l * randy + self.second_sample_l * (1.0 - randy);
            }
            if (1.0..2.0).contains(&randy) {
                bridgerectifier =
                    self.second_sample_l * (randy - 1.0) + self.third_sample_l * (2.0 - randy);
            }
            if (2.0..3.0).contains(&randy) {
                bridgerectifier =
                    self.third_sample_l * (randy - 2.0) + self.fourth_sample_l * (3.0 - randy);
            }
            if (3.0..4.0).contains(&randy) {
                bridgerectifier =
                    self.fourth_sample_l * (randy - 3.0) + self.fifth_sample_l * (4.0 - randy);
            }
            self.fifth_sample_l = self.fourth_sample_l;
            self.fourth_sample_l = self.third_sample_l;
            self.third_sample_l = self.second_sample_l;
            self.second_sample_l = input_sample_l;
            input_sample_l = bridgerectifier;
            bridgerectifier = input_sample_r;
            randy = bias + f64::from(self.noise.right) / crate::noise::UINT_MAX * noise;
            if (0.0..1.0).contains(&randy) {
                bridgerectifier = input_sample_r * randy + self.second_sample_r * (1.0 - randy);
            }
            if (1.0..2.0).contains(&randy) {
                bridgerectifier =
                    self.second_sample_r * (randy - 1.0) + self.third_sample_r * (2.0 - randy);
            }
            if (2.0..3.0).contains(&randy) {
                bridgerectifier =
                    self.third_sample_r * (randy - 2.0) + self.fourth_sample_r * (3.0 - randy);
            }
            if (3.0..4.0).contains(&randy) {
                bridgerectifier =
                    self.fourth_sample_r * (randy - 3.0) + self.fifth_sample_r * (4.0 - randy);
            }
            self.fifth_sample_r = self.fourth_sample_r;
            self.fourth_sample_r = self.third_sample_r;
            self.third_sample_r = self.second_sample_r;
            self.second_sample_r = input_sample_r;
            input_sample_r = bridgerectifier;
            bridgerectifier = f64::abs(input_sample_l) * density_a;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier / density_a;
            } else {
                input_sample_l = -bridgerectifier / density_a;
            }
            bridgerectifier = f64::abs(input_sample_r) * density_a;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier / density_a;
            } else {
                input_sample_r = -bridgerectifier / density_a;
            }
            input_sample_l *= treble_gain_trim;
            input_sample_r *= treble_gain_trim;
            bass_sample_l *= bass_gain_trim;
            bass_sample_r *= bass_gain_trim;
            input_sample_l += bass_sample_l;
            input_sample_r += bass_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
