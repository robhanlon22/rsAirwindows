//! DrumSlam · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DrumSlam",
    "rsdrsl",
    &[
        Parameter::new("Drive", 0.0).linear(1.0, 4.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_cl: f64,
    iir_sample_dl: f64,
    iir_sample_el: f64,
    iir_sample_fl: f64,
    iir_sample_gl: f64,
    iir_sample_hl: f64,
    last_sample_l: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    iir_sample_er: f64,
    iir_sample_fr: f64,
    iir_sample_gr: f64,
    iir_sample_hr: f64,
    last_sample_r: f64,
    fp_flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_cl: 0.0,
            iir_sample_dl: 0.0,
            iir_sample_el: 0.0,
            iir_sample_fl: 0.0,
            iir_sample_gl: 0.0,
            iir_sample_hl: 0.0,
            last_sample_l: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            iir_sample_cr: 0.0,
            iir_sample_dr: 0.0,
            iir_sample_er: 0.0,
            iir_sample_fr: 0.0,
            iir_sample_gr: 0.0,
            iir_sample_hr: 0.0,
            last_sample_r: 0.0,
            fp_flip: true,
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
        let &[control_drive, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut iir_amount_l: f64 = 0.0819;
        iir_amount_l /= overallscale;
        let mut iir_amount_h: f64 = 0.377933067;
        iir_amount_h /= overallscale;
        let drive = f64::from(control_drive) * 3.0 + 1.0;
        let out = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut low_sample_l: f64;
            let mut low_sample_r: f64;
            let mut mid_sample_l: f64;
            let mut mid_sample_r: f64;
            let mut high_sample_l: f64;
            let mut high_sample_r: f64;
            input_sample_l *= drive;
            input_sample_r *= drive;
            if self.fp_flip {
                self.iir_sample_al =
                    self.iir_sample_al * (1.0 - iir_amount_l) + input_sample_l * iir_amount_l;
                self.iir_sample_bl =
                    self.iir_sample_bl * (1.0 - iir_amount_l) + self.iir_sample_al * iir_amount_l;
                low_sample_l = self.iir_sample_bl;
                self.iir_sample_ar =
                    self.iir_sample_ar * (1.0 - iir_amount_l) + input_sample_r * iir_amount_l;
                self.iir_sample_br =
                    self.iir_sample_br * (1.0 - iir_amount_l) + self.iir_sample_ar * iir_amount_l;
                low_sample_r = self.iir_sample_br;
                self.iir_sample_el =
                    self.iir_sample_el * (1.0 - iir_amount_h) + input_sample_l * iir_amount_h;
                self.iir_sample_fl =
                    self.iir_sample_fl * (1.0 - iir_amount_h) + self.iir_sample_el * iir_amount_h;
                mid_sample_l = self.iir_sample_fl - self.iir_sample_bl;
                self.iir_sample_er =
                    self.iir_sample_er * (1.0 - iir_amount_h) + input_sample_r * iir_amount_h;
                self.iir_sample_fr =
                    self.iir_sample_fr * (1.0 - iir_amount_h) + self.iir_sample_er * iir_amount_h;
                mid_sample_r = self.iir_sample_fr - self.iir_sample_br;
                high_sample_l = input_sample_l - self.iir_sample_fl;
                high_sample_r = input_sample_r - self.iir_sample_fr;
            } else {
                self.iir_sample_cl =
                    self.iir_sample_cl * (1.0 - iir_amount_l) + input_sample_l * iir_amount_l;
                self.iir_sample_dl =
                    self.iir_sample_dl * (1.0 - iir_amount_l) + self.iir_sample_cl * iir_amount_l;
                low_sample_l = self.iir_sample_dl;
                self.iir_sample_cr =
                    self.iir_sample_cr * (1.0 - iir_amount_l) + input_sample_r * iir_amount_l;
                self.iir_sample_dr =
                    self.iir_sample_dr * (1.0 - iir_amount_l) + self.iir_sample_cr * iir_amount_l;
                low_sample_r = self.iir_sample_dr;
                self.iir_sample_gl =
                    self.iir_sample_gl * (1.0 - iir_amount_h) + input_sample_l * iir_amount_h;
                self.iir_sample_hl =
                    self.iir_sample_hl * (1.0 - iir_amount_h) + self.iir_sample_gl * iir_amount_h;
                mid_sample_l = self.iir_sample_hl - self.iir_sample_dl;
                self.iir_sample_gr =
                    self.iir_sample_gr * (1.0 - iir_amount_h) + input_sample_r * iir_amount_h;
                self.iir_sample_hr =
                    self.iir_sample_hr * (1.0 - iir_amount_h) + self.iir_sample_gr * iir_amount_h;
                mid_sample_r = self.iir_sample_hr - self.iir_sample_dr;
                high_sample_l = input_sample_l - self.iir_sample_hl;
                high_sample_r = input_sample_r - self.iir_sample_hr;
            }
            self.fp_flip = !self.fp_flip;
            low_sample_l = low_sample_l.clamp(-1.0, 1.0);
            low_sample_r = low_sample_r.clamp(-1.0, 1.0);
            low_sample_l -=
                low_sample_l * (f64::abs(low_sample_l) * 0.448) * (f64::abs(low_sample_l) * 0.448);
            low_sample_r -=
                low_sample_r * (f64::abs(low_sample_r) * 0.448) * (f64::abs(low_sample_r) * 0.448);
            low_sample_l *= drive;
            low_sample_r *= drive;
            high_sample_l = high_sample_l.clamp(-1.0, 1.0);
            high_sample_r = high_sample_r.clamp(-1.0, 1.0);
            high_sample_l -= high_sample_l
                * (f64::abs(high_sample_l) * 0.599)
                * (f64::abs(high_sample_l) * 0.599);
            high_sample_r -= high_sample_r
                * (f64::abs(high_sample_r) * 0.599)
                * (f64::abs(high_sample_r) * 0.599);
            high_sample_l *= drive;
            high_sample_r *= drive;
            mid_sample_l *= drive;
            mid_sample_r *= drive;
            let mut skew: f64 = mid_sample_l - self.last_sample_l;
            self.last_sample_l = mid_sample_l;
            let mut bridgerectifier = f64::abs(skew);
            if bridgerectifier > 3.1415926 {
                bridgerectifier = 3.1415926;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if skew > 0.0 {
                skew = bridgerectifier * 3.1415926;
            } else {
                skew = -bridgerectifier * 3.1415926;
            }
            skew *= mid_sample_l;
            skew *= 1.557079633;
            bridgerectifier = f64::abs(mid_sample_l);
            bridgerectifier += skew;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            bridgerectifier *= drive;
            bridgerectifier += skew;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if mid_sample_l > 0.0 {
                mid_sample_l = bridgerectifier;
            } else {
                mid_sample_l = -bridgerectifier;
            }
            skew = mid_sample_r - self.last_sample_r;
            self.last_sample_r = mid_sample_r;
            bridgerectifier = f64::abs(skew);
            if bridgerectifier > 3.1415926 {
                bridgerectifier = 3.1415926;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if skew > 0.0 {
                skew = bridgerectifier * 3.1415926;
            } else {
                skew = -bridgerectifier * 3.1415926;
            }
            skew *= mid_sample_r;
            skew *= 1.557079633;
            bridgerectifier = f64::abs(mid_sample_r);
            bridgerectifier += skew;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            bridgerectifier *= drive;
            bridgerectifier += skew;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if mid_sample_r > 0.0 {
                mid_sample_r = bridgerectifier;
            } else {
                mid_sample_r = -bridgerectifier;
            }
            input_sample_l = (low_sample_l + mid_sample_l + high_sample_l) / drive * out;
            input_sample_r = (low_sample_r + mid_sample_r + high_sample_r) / drive * out;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
