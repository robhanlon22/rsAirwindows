//! TexturizeMS · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TexturizeMS",
    "rstexu",
    &[
        Parameter::new("BrightM", 0.5),
        Parameter::new("PunchyM", 0.5),
        Parameter::new("DryWetM", 0.5),
        Parameter::new("BrightS", 0.5),
        Parameter::new("PunchyS", 0.5),
        Parameter::new("DryWetS", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    polarity_m: bool,
    last_sample_m: f64,
    iir_sample_m: f64,
    noise_am: f64,
    noise_bm: f64,
    noise_cm: f64,
    flip_m: bool,
    polarity_s: bool,
    last_sample_s: f64,
    iir_sample_s: f64,
    noise_as: f64,
    noise_bs: f64,
    noise_cs: f64,
    flip_s: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            polarity_m: false,
            last_sample_m: 0.0,
            iir_sample_m: 0.0,
            noise_am: 0.0,
            noise_bm: 0.0,
            noise_cm: 0.0,
            flip_m: true,
            polarity_s: false,
            last_sample_s: 0.0,
            iir_sample_s: 0.0,
            noise_as: 0.0,
            noise_bs: 0.0,
            noise_cs: 0.0,
            flip_s: true,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_bright_m, control_punchy_m, control_dry_wet_m, control_bright_s, control_punchy_s, control_dry_wet_s] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let slew_amount_m: f64 =
            (f64::powf(f64::from(control_bright_m), 2.0) * 4.0 + 0.71) / overallscale;
        let dyn_amount_m = f64::powf(f64::from(control_punchy_m), 2.0);
        let wet_m = f64::powf(f64::from(control_dry_wet_m), 5.0);
        let slew_amount_s: f64 =
            (f64::powf(f64::from(control_bright_s), 2.0) * 4.0 + 0.71) / overallscale;
        let dyn_amount_s = f64::powf(f64::from(control_punchy_s), 2.0);
        let wet_s = f64::powf(f64::from(control_dry_wet_s), 5.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut mid: f64 = input_sample_l + input_sample_r;
            let mut side: f64 = input_sample_l - input_sample_r;
            let dry_sample_m: f64 = mid;
            let dry_sample_s: f64 = side;
            if mid < 0.0 {
                if self.polarity_m {
                    self.flip_m = self.noise_am < 0.0;
                }
                self.polarity_m = false;
            } else {
                self.polarity_m = true;
            }
            if self.flip_m {
                self.noise_am += f64::from(self.noise.left) / crate::noise::UINT_MAX;
            } else {
                self.noise_am -= f64::from(self.noise.left) / crate::noise::UINT_MAX;
            }
            self.flip_m = !self.flip_m;
            mid = mid.clamp(-1.0, 1.0);
            if dyn_amount_m < 0.4999 {
                mid = mid * dyn_amount_m * 2.0 + f64::sin(mid) * (1.0 - dyn_amount_m * 2.0);
            }
            if dyn_amount_m > 0.5001 {
                mid = f64::asin(mid) * (dyn_amount_m * 2.0 - 1.0)
                    + mid * (1.0 - (dyn_amount_m * 2.0 - 1.0));
            }
            self.noise_bm = f64::sin(self.noise_am * (0.2 - dyn_amount_m * 0.125) * f64::abs(mid));
            let mut slew = f64::abs(mid - self.last_sample_m) * slew_amount_m;
            self.last_sample_m = mid * (0.86 - dyn_amount_m * 0.125);
            if slew > 1.0 {
                slew = 1.0;
            }
            let mut iir_intensity: f64 = slew;
            iir_intensity *= 2.472;
            iir_intensity *= iir_intensity;
            if iir_intensity > 1.0 {
                iir_intensity = 1.0;
            }
            self.iir_sample_m =
                self.iir_sample_m * (1.0 - iir_intensity) + self.noise_bm * iir_intensity;
            self.noise_bm = self.iir_sample_m;
            self.noise_bm = self.noise_bm * slew + self.noise_cm * (1.0 - slew);
            self.noise_cm = self.noise_bm;
            mid = self.noise_cm * wet_m + dry_sample_m * (1.0 - wet_m);
            if side < 0.0 {
                if self.polarity_s {
                    self.flip_s = self.noise_as < 0.0;
                }
                self.polarity_s = false;
            } else {
                self.polarity_s = true;
            }
            if self.flip_s {
                self.noise_as += f64::from(self.noise.right) / crate::noise::UINT_MAX;
            } else {
                self.noise_as -= f64::from(self.noise.right) / crate::noise::UINT_MAX;
            }
            self.flip_s = !self.flip_s;
            side = side.clamp(-1.0, 1.0);
            if dyn_amount_s < 0.4999 {
                side = side * dyn_amount_s * 2.0 + f64::sin(side) * (1.0 - dyn_amount_s * 2.0);
            }
            if dyn_amount_s > 0.5001 {
                side = f64::asin(side) * (dyn_amount_s * 2.0 - 1.0)
                    + side * (1.0 - (dyn_amount_s * 2.0 - 1.0));
            }
            self.noise_bs = f64::sin(self.noise_as * (0.2 - dyn_amount_s * 0.125) * f64::abs(side));
            slew = f64::abs(side - self.last_sample_s) * slew_amount_s;
            self.last_sample_s = side * (0.86 - dyn_amount_s * 0.125);
            if slew > 1.0 {
                slew = 1.0;
            }
            iir_intensity = slew;
            iir_intensity *= 2.472;
            iir_intensity *= iir_intensity;
            if iir_intensity > 1.0 {
                iir_intensity = 1.0;
            }
            self.iir_sample_s =
                self.iir_sample_s * (1.0 - iir_intensity) + self.noise_bs * iir_intensity;
            self.noise_bs = self.iir_sample_s;
            self.noise_bs = self.noise_bs * slew + self.noise_cs * (1.0 - slew);
            self.noise_cs = self.noise_bs;
            side = self.noise_cs * wet_s + dry_sample_s * (1.0 - wet_s);
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
