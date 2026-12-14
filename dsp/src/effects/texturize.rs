//! Texturize · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Texturize",
    "rstext",
    &[
        Parameter::new("Bright", 0.5),
        Parameter::new("Punchy", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    polarity_l: bool,
    last_sample_l: f64,
    iir_sample_l: f64,
    noise_al: f64,
    noise_bl: f64,
    noise_cl: f64,
    flip_l: bool,
    polarity_r: bool,
    last_sample_r: f64,
    iir_sample_r: f64,
    noise_ar: f64,
    noise_br: f64,
    noise_cr: f64,
    flip_r: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            polarity_l: false,
            last_sample_l: 0.0,
            iir_sample_l: 0.0,
            noise_al: 0.0,
            noise_bl: 0.0,
            noise_cl: 0.0,
            flip_l: true,
            polarity_r: false,
            last_sample_r: 0.0,
            iir_sample_r: 0.0,
            noise_ar: 0.0,
            noise_br: 0.0,
            noise_cr: 0.0,
            flip_r: true,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_bright, control_punchy, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let slew_amount: f64 =
            (f64::powf(f64::from(control_bright), 2.0) * 4.0 + 0.71) / overallscale;
        let dyn_amount = f64::powf(f64::from(control_punchy), 2.0);
        let wet = f64::powf(f64::from(control_dry_wet), 5.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if input_sample_l < 0.0 {
                if self.polarity_l {
                    self.flip_l = self.noise_al < 0.0;
                }
                self.polarity_l = false;
            } else {
                self.polarity_l = true;
            }
            if input_sample_r < 0.0 {
                if self.polarity_r {
                    self.flip_r = self.noise_ar < 0.0;
                }
                self.polarity_r = false;
            } else {
                self.polarity_r = true;
            }
            if self.flip_l {
                self.noise_al += f64::from(self.noise.left) / crate::noise::UINT_MAX;
            } else {
                self.noise_al -= f64::from(self.noise.left) / crate::noise::UINT_MAX;
            }
            self.flip_l = !self.flip_l;
            if self.flip_r {
                self.noise_ar += f64::from(self.noise.right) / crate::noise::UINT_MAX;
            } else {
                self.noise_ar -= f64::from(self.noise.right) / crate::noise::UINT_MAX;
            }
            self.flip_r = !self.flip_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if dyn_amount < 0.4999 {
                input_sample_l = input_sample_l * dyn_amount * 2.0
                    + f64::sin(input_sample_l) * (1.0 - dyn_amount * 2.0);
                input_sample_r = input_sample_r * dyn_amount * 2.0
                    + f64::sin(input_sample_r) * (1.0 - dyn_amount * 2.0);
            }
            if dyn_amount > 0.5001 {
                input_sample_l = f64::asin(input_sample_l) * (dyn_amount * 2.0 - 1.0)
                    + input_sample_l * (1.0 - (dyn_amount * 2.0 - 1.0));
                input_sample_r = f64::asin(input_sample_r) * (dyn_amount * 2.0 - 1.0)
                    + input_sample_r * (1.0 - (dyn_amount * 2.0 - 1.0));
            }
            self.noise_bl =
                f64::sin(self.noise_al * (0.2 - dyn_amount * 0.125) * f64::abs(input_sample_l));
            self.noise_br =
                f64::sin(self.noise_ar * (0.2 - dyn_amount * 0.125) * f64::abs(input_sample_r));
            let mut slew_l = f64::abs(input_sample_l - self.last_sample_l) * slew_amount;
            self.last_sample_l = input_sample_l * (0.86 - dyn_amount * 0.125);
            if slew_l > 1.0 {
                slew_l = 1.0;
            }
            let mut iir_intensity_l: f64 = slew_l;
            iir_intensity_l *= 2.472;
            iir_intensity_l *= iir_intensity_l;
            if iir_intensity_l > 1.0 {
                iir_intensity_l = 1.0;
            }
            let mut slew_r = f64::abs(input_sample_r - self.last_sample_r) * slew_amount;
            self.last_sample_r = input_sample_r * (0.86 - dyn_amount * 0.125);
            if slew_r > 1.0 {
                slew_r = 1.0;
            }
            let mut iir_intensity_r: f64 = slew_r;
            iir_intensity_r *= 2.472;
            iir_intensity_r *= iir_intensity_r;
            if iir_intensity_r > 1.0 {
                iir_intensity_r = 1.0;
            }
            self.iir_sample_l =
                self.iir_sample_l * (1.0 - iir_intensity_l) + self.noise_bl * iir_intensity_l;
            self.noise_bl = self.iir_sample_l;
            self.noise_bl = self.noise_bl * slew_l + self.noise_cl * (1.0 - slew_l);
            self.noise_cl = self.noise_bl;
            self.iir_sample_r =
                self.iir_sample_r * (1.0 - iir_intensity_r) + self.noise_br * iir_intensity_r;
            self.noise_br = self.iir_sample_r;
            self.noise_br = self.noise_br * slew_r + self.noise_cr * (1.0 - slew_r);
            self.noise_cr = self.noise_br;
            input_sample_l = self.noise_cl * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = self.noise_cr * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
