//! Air · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Air",
    "rsaiyr",
    &[
        Parameter::new("22K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("15K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("11K tap", 0.5).linear(-1.0, 1.0),
        Parameter::new("filters Q", 0.0),
        Parameter::new("Output Level", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    air_prev_al: f64,
    air_even_al: f64,
    air_odd_al: f64,
    air_factor_al: f64,
    air_prev_bl: f64,
    air_even_bl: f64,
    air_odd_bl: f64,
    air_factor_bl: f64,
    air_prev_cl: f64,
    air_even_cl: f64,
    air_odd_cl: f64,
    air_factor_cl: f64,
    triplet_prev_l: f64,
    triplet_mid_l: f64,
    triplet_al: f64,
    triplet_bl: f64,
    triplet_cl: f64,
    triplet_factor_l: f64,
    air_prev_ar: f64,
    air_even_ar: f64,
    air_odd_ar: f64,
    air_factor_ar: f64,
    air_prev_br: f64,
    air_even_br: f64,
    air_odd_br: f64,
    air_factor_br: f64,
    air_prev_cr: f64,
    air_even_cr: f64,
    air_odd_cr: f64,
    air_factor_cr: f64,
    triplet_prev_r: f64,
    triplet_mid_r: f64,
    triplet_ar: f64,
    triplet_br: f64,
    triplet_cr: f64,
    triplet_factor_r: f64,
    flip_a: bool,
    flip_b: bool,
    flop: bool,
    count: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            air_prev_al: 0.0,
            air_even_al: 0.0,
            air_odd_al: 0.0,
            air_factor_al: 0.0,
            air_prev_bl: 0.0,
            air_even_bl: 0.0,
            air_odd_bl: 0.0,
            air_factor_bl: 0.0,
            air_prev_cl: 0.0,
            air_even_cl: 0.0,
            air_odd_cl: 0.0,
            air_factor_cl: 0.0,
            triplet_prev_l: 0.0,
            triplet_mid_l: 0.0,
            triplet_al: 0.0,
            triplet_bl: 0.0,
            triplet_cl: 0.0,
            triplet_factor_l: 0.0,
            air_prev_ar: 0.0,
            air_even_ar: 0.0,
            air_odd_ar: 0.0,
            air_factor_ar: 0.0,
            air_prev_br: 0.0,
            air_even_br: 0.0,
            air_odd_br: 0.0,
            air_factor_br: 0.0,
            air_prev_cr: 0.0,
            air_even_cr: 0.0,
            air_odd_cr: 0.0,
            air_factor_cr: 0.0,
            triplet_prev_r: 0.0,
            triplet_mid_r: 0.0,
            triplet_ar: 0.0,
            triplet_br: 0.0,
            triplet_cr: 0.0,
            triplet_factor_r: 0.0,
            flip_a: false,
            flip_b: false,
            flop: false,
            count: 1,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_22_k_tap, control_15_k_tap, control_11_k_tap, control_filters_q, control_output_level, control_dry_wet] =
            params;
        let hi_intensity: f64 = -f64::powf(f64::from(control_22_k_tap) * 2.0 - 1.0, 3.0) * 2.0;
        let tripletintensity: f64 = -f64::powf(f64::from(control_15_k_tap) * 2.0 - 1.0, 3.0);
        let air_intensity: f64 = -f64::powf(f64::from(control_11_k_tap) * 2.0 - 1.0, 3.0) / 2.0;
        let filter_q: f64 = 2.1 - f64::from(control_filters_q);
        let output = f64::from(control_output_level);
        let wet = f64::from(control_dry_wet);
        let dry: f64 = 1.0 - wet;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut correction_l: f64;
        let mut correction_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            correction_l = 0.0;
            correction_r = 0.0;
            if self.count < 1 || self.count > 3 {
                self.count = 1;
            }
            self.triplet_factor_l = self.triplet_prev_l - input_sample_l;
            self.triplet_factor_r = self.triplet_prev_r - input_sample_r;
            match self.count {
                1 => {
                    self.triplet_al += self.triplet_factor_l;
                    self.triplet_cl -= self.triplet_factor_l;
                    self.triplet_factor_l = self.triplet_al * tripletintensity;
                    self.triplet_prev_l = self.triplet_mid_l;
                    self.triplet_mid_l = input_sample_l;
                    self.triplet_ar += self.triplet_factor_r;
                    self.triplet_cr -= self.triplet_factor_r;
                    self.triplet_factor_r = self.triplet_ar * tripletintensity;
                    self.triplet_prev_r = self.triplet_mid_r;
                    self.triplet_mid_r = input_sample_r;
                }
                2 => {
                    self.triplet_bl += self.triplet_factor_l;
                    self.triplet_al -= self.triplet_factor_l;
                    self.triplet_factor_l = self.triplet_bl * tripletintensity;
                    self.triplet_prev_l = self.triplet_mid_l;
                    self.triplet_mid_l = input_sample_l;
                    self.triplet_br += self.triplet_factor_r;
                    self.triplet_ar -= self.triplet_factor_r;
                    self.triplet_factor_r = self.triplet_br * tripletintensity;
                    self.triplet_prev_r = self.triplet_mid_r;
                    self.triplet_mid_r = input_sample_r;
                }
                3 => {
                    self.triplet_cl += self.triplet_factor_l;
                    self.triplet_bl -= self.triplet_factor_l;
                    self.triplet_factor_l = self.triplet_cl * tripletintensity;
                    self.triplet_prev_l = self.triplet_mid_l;
                    self.triplet_mid_l = input_sample_l;
                    self.triplet_cr += self.triplet_factor_r;
                    self.triplet_br -= self.triplet_factor_r;
                    self.triplet_factor_r = self.triplet_cr * tripletintensity;
                    self.triplet_prev_r = self.triplet_mid_r;
                    self.triplet_mid_r = input_sample_r;
                }
                _ => {}
            }
            self.triplet_al /= filter_q;
            self.triplet_bl /= filter_q;
            self.triplet_cl /= filter_q;
            correction_l += self.triplet_factor_l;
            self.triplet_ar /= filter_q;
            self.triplet_br /= filter_q;
            self.triplet_cr /= filter_q;
            correction_r += self.triplet_factor_r;
            self.count += 1;
            if self.flop {
                self.air_factor_al = self.air_prev_al - input_sample_l;
                self.air_factor_ar = self.air_prev_ar - input_sample_r;
                if self.flip_a {
                    self.air_even_al += self.air_factor_al;
                    self.air_odd_al -= self.air_factor_al;
                    self.air_factor_al = self.air_even_al * air_intensity;
                    self.air_even_ar += self.air_factor_ar;
                    self.air_odd_ar -= self.air_factor_ar;
                    self.air_factor_ar = self.air_even_ar * air_intensity;
                } else {
                    self.air_odd_al += self.air_factor_al;
                    self.air_even_al -= self.air_factor_al;
                    self.air_factor_al = self.air_odd_al * air_intensity;
                    self.air_odd_ar += self.air_factor_ar;
                    self.air_even_ar -= self.air_factor_ar;
                    self.air_factor_ar = self.air_odd_ar * air_intensity;
                }
                self.air_odd_al =
                    (self.air_odd_al - (self.air_odd_al - self.air_even_al) / 256.0) / filter_q;
                self.air_even_al =
                    (self.air_even_al - (self.air_even_al - self.air_odd_al) / 256.0) / filter_q;
                self.air_prev_al = input_sample_l;
                correction_l += self.air_factor_al;
                self.air_odd_ar =
                    (self.air_odd_ar - (self.air_odd_ar - self.air_even_ar) / 256.0) / filter_q;
                self.air_even_ar =
                    (self.air_even_ar - (self.air_even_ar - self.air_odd_ar) / 256.0) / filter_q;
                self.air_prev_ar = input_sample_r;
                correction_r += self.air_factor_ar;
                self.flip_a = !self.flip_a;
            } else {
                self.air_factor_bl = self.air_prev_bl - input_sample_l;
                self.air_factor_br = self.air_prev_br - input_sample_r;
                if self.flip_b {
                    self.air_even_bl += self.air_factor_bl;
                    self.air_odd_bl -= self.air_factor_bl;
                    self.air_factor_bl = self.air_even_bl * air_intensity;
                    self.air_even_br += self.air_factor_br;
                    self.air_odd_br -= self.air_factor_br;
                    self.air_factor_br = self.air_even_br * air_intensity;
                } else {
                    self.air_odd_bl += self.air_factor_bl;
                    self.air_even_bl -= self.air_factor_bl;
                    self.air_factor_bl = self.air_odd_bl * air_intensity;
                    self.air_odd_br += self.air_factor_br;
                    self.air_even_br -= self.air_factor_br;
                    self.air_factor_br = self.air_odd_br * air_intensity;
                }
                self.air_odd_bl =
                    (self.air_odd_bl - (self.air_odd_bl - self.air_even_bl) / 256.0) / filter_q;
                self.air_even_bl =
                    (self.air_even_bl - (self.air_even_bl - self.air_odd_bl) / 256.0) / filter_q;
                self.air_prev_bl = input_sample_l;
                correction_l += self.air_factor_bl;
                self.air_odd_br =
                    (self.air_odd_br - (self.air_odd_br - self.air_even_br) / 256.0) / filter_q;
                self.air_even_br =
                    (self.air_even_br - (self.air_even_br - self.air_odd_br) / 256.0) / filter_q;
                self.air_prev_br = input_sample_r;
                correction_r += self.air_factor_br;
                self.flip_b = !self.flip_b;
            }
            self.air_factor_cl = self.air_prev_cl - input_sample_l;
            self.air_factor_cr = self.air_prev_cr - input_sample_r;
            if self.flop {
                self.air_even_cl += self.air_factor_cl;
                self.air_odd_cl -= self.air_factor_cl;
                self.air_factor_cl = self.air_even_cl * hi_intensity;
                self.air_even_cr += self.air_factor_cr;
                self.air_odd_cr -= self.air_factor_cr;
                self.air_factor_cr = self.air_even_cr * hi_intensity;
            } else {
                self.air_odd_cl += self.air_factor_cl;
                self.air_even_cl -= self.air_factor_cl;
                self.air_factor_cl = self.air_odd_cl * hi_intensity;
                self.air_odd_cr += self.air_factor_cr;
                self.air_even_cr -= self.air_factor_cr;
                self.air_factor_cr = self.air_odd_cr * hi_intensity;
            }
            self.air_odd_cl =
                (self.air_odd_cl - (self.air_odd_cl - self.air_even_cl) / 256.0) / filter_q;
            self.air_even_cl =
                (self.air_even_cl - (self.air_even_cl - self.air_odd_cl) / 256.0) / filter_q;
            self.air_prev_cl = input_sample_l;
            correction_l += self.air_factor_cl;
            self.air_odd_cr =
                (self.air_odd_cr - (self.air_odd_cr - self.air_even_cr) / 256.0) / filter_q;
            self.air_even_cr =
                (self.air_even_cr - (self.air_even_cr - self.air_odd_cr) / 256.0) / filter_q;
            self.air_prev_cr = input_sample_r;
            correction_r += self.air_factor_cr;
            self.flop = !self.flop;
            input_sample_l += correction_l;
            input_sample_r += correction_r;
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            if wet < 1.0 {
                input_sample_l = dry_sample_l * dry + input_sample_l * wet;
                input_sample_r = dry_sample_r * dry + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
