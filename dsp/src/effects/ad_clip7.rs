//! ADClip7 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Normal", "Atten", "Clips"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ADClip7",
    "rsadcr",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Soften", 0.5),
        Parameter::new("Enhance", 0.5),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    last_sample_r: f64,
    b_l: Box<[f32]>,
    b_r: Box<[f32]>,
    gcount: i32,
    lows_l: f64,
    lows_r: f64,
    iir_lows_al: f64,
    iir_lows_ar: f64,
    iir_lows_bl: f64,
    iir_lows_br: f64,
    refclip_l: f64,
    refclip_r: f64,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            last_sample_l: 0.0,
            last_sample_r: 0.0,
            b_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_l), 0.0, 22200),
            b_r: crate::buffer(old.map(|s| &mut s.b_r), 0.0, 22200),
            gcount: 0,
            lows_l: 0.0,
            lows_r: 0.0,
            iir_lows_al: 0.0,
            iir_lows_ar: 0.0,
            iir_lows_bl: 0.0,
            iir_lows_br: 0.0,
            refclip_l: 0.99,
            refclip_r: 0.99,
        }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_soften, control_enhance, control_mode] = params;
        let overallscale = crate::math::scale(sample_rate);
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let input_gain = f64::powf(10.0, f64::from(control_boost) * 18.0 / 20.0);
        let softness = f64::from(control_soften) * fp_new;
        let hardness: f64 = 1.0 - softness;
        let highslift: f64 = 0.307 * f64::from(control_enhance);
        let adjust = f64::powf(highslift, 3.0) * 0.416;
        let subslift: f64 = 0.796 * f64::from(control_enhance);
        let calibsubs: f64 = subslift / 53.0;
        let invcalibsubs: f64 = 1.0 - calibsubs;
        let subs: f64 = 0.81 + calibsubs * 2.0;
        let mut bridgerectifier: f64;
        let mode = MODES.index(control_mode) + 1;
        let mut overshoot_l: f64;
        let mut overshoot_r: f64;
        let mut offset_h1: f64 = 1.84;
        offset_h1 *= overallscale;
        let offset_h2: f64 = offset_h1 * 1.9;
        let offset_h3: f64 = offset_h1 * 2.7;
        let mut offset_l1: f64 = 612.0;
        offset_l1 *= overallscale;
        let offset_l2: f64 = offset_l1 * 2.0;
        let ref_h1: i32 = f64::floor(offset_h1) as i32;
        let ref_h2: i32 = f64::floor(offset_h2) as i32;
        let ref_h3: i32 = f64::floor(offset_h3) as i32;
        let ref_l1: i32 = f64::floor(offset_l1) as i32;
        let ref_l2: i32 = f64::floor(offset_l2) as i32;
        let mut temp: i32;
        let fraction_h1: f64 = offset_h1 - f64::floor(offset_h1);
        let fraction_h2: f64 = offset_h2 - f64::floor(offset_h2);
        let fraction_h3: f64 = offset_h3 - f64::floor(offset_h3);
        let minus_h1: f64 = 1.0 - fraction_h1;
        let minus_h2: f64 = 1.0 - fraction_h2;
        let minus_h3: f64 = 1.0 - fraction_h3;
        let mut highs_l: f64 = 0.0;
        let mut highs_r: f64 = 0.0;
        let mut count: i32;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if input_gain != 1.0 {
                input_sample_l *= input_gain;
                input_sample_r *= input_gain;
            }
            overshoot_l = f64::abs(input_sample_l) - self.refclip_l;
            overshoot_r = f64::abs(input_sample_r) - self.refclip_r;
            if overshoot_l < 0.0 {
                overshoot_l = 0.0;
            }
            if overshoot_r < 0.0 {
                overshoot_r = 0.0;
            }
            if self.gcount < 0 || self.gcount > 11020 {
                self.gcount = 11020;
            }
            count = self.gcount;
            self.b_l[(count + 11020) as usize] = {
                self.b_l[count as usize] = overshoot_l as f32;
                self.b_l[count as usize]
            };
            self.b_r[(count + 11020) as usize] = {
                self.b_r[count as usize] = overshoot_r as f32;
                self.b_r[count as usize]
            };
            self.gcount -= 1;
            if highslift > 0.0 {
                temp = count + ref_h3;
                highs_l = -(f64::from(self.b_l[temp as usize]) * minus_h3);
                highs_l -= f64::from(self.b_l[(temp + 1) as usize]);
                highs_l -= f64::from(self.b_l[(temp + 2) as usize]) * fraction_h3;
                highs_l += f64::from(
                    (self.b_l[temp as usize]
                        - self.b_l[(temp + 1) as usize]
                        - (self.b_l[(temp + 1) as usize] - self.b_l[(temp + 2) as usize]))
                        / 50.0f32,
                );
                highs_l *= adjust;
                highs_r = -(f64::from(self.b_r[temp as usize]) * minus_h3);
                highs_r -= f64::from(self.b_r[(temp + 1) as usize]);
                highs_r -= f64::from(self.b_r[(temp + 2) as usize]) * fraction_h3;
                highs_r += f64::from(
                    (self.b_r[temp as usize]
                        - self.b_r[(temp + 1) as usize]
                        - (self.b_r[(temp + 1) as usize] - self.b_r[(temp + 2) as usize]))
                        / 50.0f32,
                );
                highs_r *= adjust;
                temp = count + ref_h2;
                highs_l += f64::from(self.b_l[temp as usize]) * minus_h2;
                highs_l += f64::from(self.b_l[(temp + 1) as usize]);
                highs_l += f64::from(self.b_l[(temp + 2) as usize]) * fraction_h2;
                highs_l -= f64::from(
                    (self.b_l[temp as usize]
                        - self.b_l[(temp + 1) as usize]
                        - (self.b_l[(temp + 1) as usize] - self.b_l[(temp + 2) as usize]))
                        / 50.0f32,
                );
                highs_l *= adjust;
                highs_r += f64::from(self.b_r[temp as usize]) * minus_h2;
                highs_r += f64::from(self.b_r[(temp + 1) as usize]);
                highs_r += f64::from(self.b_r[(temp + 2) as usize]) * fraction_h2;
                highs_r -= f64::from(
                    (self.b_r[temp as usize]
                        - self.b_r[(temp + 1) as usize]
                        - (self.b_r[(temp + 1) as usize] - self.b_r[(temp + 2) as usize]))
                        / 50.0f32,
                );
                highs_r *= adjust;
                temp = count + ref_h1;
                highs_l -= f64::from(self.b_l[temp as usize]) * minus_h1;
                highs_l -= f64::from(self.b_l[(temp + 1) as usize]);
                highs_l -= f64::from(self.b_l[(temp + 2) as usize]) * fraction_h1;
                highs_l += f64::from(
                    (self.b_l[temp as usize]
                        - self.b_l[(temp + 1) as usize]
                        - (self.b_l[(temp + 1) as usize] - self.b_l[(temp + 2) as usize]))
                        / 50.0f32,
                );
                highs_l *= adjust;
                highs_r -= f64::from(self.b_r[temp as usize]) * minus_h1;
                highs_r -= f64::from(self.b_r[(temp + 1) as usize]);
                highs_r -= f64::from(self.b_r[(temp + 2) as usize]) * fraction_h1;
                highs_r += f64::from(
                    (self.b_r[temp as usize]
                        - self.b_r[(temp + 1) as usize]
                        - (self.b_r[(temp + 1) as usize] - self.b_r[(temp + 2) as usize]))
                        / 50.0f32,
                );
                highs_r *= adjust;
            }
            bridgerectifier = f64::sin(f64::abs(highs_l) * hardness);
            if highs_l > 0.0 {
                highs_l = bridgerectifier;
            } else {
                highs_l = -bridgerectifier;
            }
            bridgerectifier = f64::sin(f64::abs(highs_r) * hardness);
            if highs_r > 0.0 {
                highs_r = bridgerectifier;
            } else {
                highs_r = -bridgerectifier;
            }
            if subslift > 0.0 {
                self.lows_l *= subs;
                self.lows_r *= subs;
                temp = count + ref_l1;
                self.lows_l -= f64::from(self.b_l[(temp + 127) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 113) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 109) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 107) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 103) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 101) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 97) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 89) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 83) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 79) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 73) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 71) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 67) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 61) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 59) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 53) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 47) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 43) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 41) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 37) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 31) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 29) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 23) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 19) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 17) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 13) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 11) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 7) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 5) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 3) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 2) as usize]);
                self.lows_l -= f64::from(self.b_l[(temp + 1) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 127) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 113) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 109) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 107) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 103) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 101) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 97) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 89) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 83) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 79) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 73) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 71) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 67) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 61) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 59) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 53) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 47) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 43) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 41) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 37) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 31) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 29) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 23) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 19) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 17) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 13) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 11) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 7) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 5) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 3) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 2) as usize]);
                self.lows_r -= f64::from(self.b_r[(temp + 1) as usize]);
                self.lows_l *= subs;
                self.lows_l *= subs;
                self.lows_r *= subs;
                self.lows_r *= subs;
                temp = count + ref_l2;
                self.lows_l += f64::from(self.b_l[(temp + 127) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 113) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 109) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 107) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 103) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 101) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 97) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 89) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 83) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 79) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 73) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 71) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 67) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 61) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 59) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 53) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 47) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 43) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 41) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 37) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 31) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 29) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 23) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 19) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 17) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 13) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 11) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 7) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 5) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 3) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 2) as usize]);
                self.lows_l += f64::from(self.b_l[(temp + 1) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 127) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 113) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 109) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 107) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 103) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 101) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 97) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 89) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 83) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 79) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 73) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 71) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 67) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 61) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 59) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 53) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 47) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 43) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 41) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 37) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 31) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 29) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 23) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 19) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 17) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 13) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 11) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 7) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 5) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 3) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 2) as usize]);
                self.lows_r += f64::from(self.b_r[(temp + 1) as usize]);
                self.lows_l *= subs;
                self.lows_r *= subs;
            }
            bridgerectifier = f64::sin(f64::abs(self.lows_l) * softness);
            if self.lows_l > 0.0 {
                self.lows_l = bridgerectifier;
            } else {
                self.lows_l = -bridgerectifier;
            }
            bridgerectifier = f64::sin(f64::abs(self.lows_r) * softness);
            if self.lows_r > 0.0 {
                self.lows_r = bridgerectifier;
            } else {
                self.lows_r = -bridgerectifier;
            }
            self.iir_lows_al = self.iir_lows_al * invcalibsubs + self.lows_l * calibsubs;
            self.lows_l = self.iir_lows_al;
            bridgerectifier = f64::sin(f64::abs(self.lows_l));
            if self.lows_l > 0.0 {
                self.lows_l = bridgerectifier;
            } else {
                self.lows_l = -bridgerectifier;
            }
            self.iir_lows_ar = self.iir_lows_ar * invcalibsubs + self.lows_r * calibsubs;
            self.lows_r = self.iir_lows_ar;
            bridgerectifier = f64::sin(f64::abs(self.lows_r));
            if self.lows_r > 0.0 {
                self.lows_r = bridgerectifier;
            } else {
                self.lows_r = -bridgerectifier;
            }
            self.iir_lows_bl = self.iir_lows_bl * invcalibsubs + self.lows_l * calibsubs;
            self.lows_l = self.iir_lows_bl;
            bridgerectifier = f64::sin(f64::abs(self.lows_l)) * 2.0;
            if self.lows_l > 0.0 {
                self.lows_l = bridgerectifier;
            } else {
                self.lows_l = -bridgerectifier;
            }
            self.iir_lows_br = self.iir_lows_br * invcalibsubs + self.lows_r * calibsubs;
            self.lows_r = self.iir_lows_br;
            bridgerectifier = f64::sin(f64::abs(self.lows_r)) * 2.0;
            if self.lows_r > 0.0 {
                self.lows_r = bridgerectifier;
            } else {
                self.lows_r = -bridgerectifier;
            }
            if highslift > 0.0 {
                input_sample_l += highs_l * (1.0 - f64::abs(input_sample_l * hardness));
            }
            if subslift > 0.0 {
                input_sample_l += self.lows_l * (1.0 - f64::abs(input_sample_l * softness));
            }
            if highslift > 0.0 {
                input_sample_r += highs_r * (1.0 - f64::abs(input_sample_r * hardness));
            }
            if subslift > 0.0 {
                input_sample_r += self.lows_r * (1.0 - f64::abs(input_sample_r * softness));
            }
            if input_sample_l > self.refclip_l && self.refclip_l > 0.9 {
                self.refclip_l -= 0.01;
            }
            if input_sample_l < -self.refclip_l && self.refclip_l > 0.9 {
                self.refclip_l -= 0.01;
            }
            if self.refclip_l < 0.99 {
                self.refclip_l += 1e-05;
            }
            if input_sample_r > self.refclip_r && self.refclip_r > 0.9 {
                self.refclip_r -= 0.01;
            }
            if input_sample_r < -self.refclip_r && self.refclip_r > 0.9 {
                self.refclip_r -= 0.01;
            }
            if self.refclip_r < 0.99 {
                self.refclip_r += 1e-05;
            }
            if self.last_sample_l >= self.refclip_l {
                if input_sample_l < self.refclip_l {
                    self.last_sample_l = self.refclip_l * hardness + input_sample_l * softness;
                } else {
                    self.last_sample_l = self.refclip_l;
                }
            }
            if self.last_sample_r >= self.refclip_r {
                if input_sample_r < self.refclip_r {
                    self.last_sample_r = self.refclip_r * hardness + input_sample_r * softness;
                } else {
                    self.last_sample_r = self.refclip_r;
                }
            }
            if self.last_sample_l <= -self.refclip_l {
                if input_sample_l > -self.refclip_l {
                    self.last_sample_l = -self.refclip_l * hardness + input_sample_l * softness;
                } else {
                    self.last_sample_l = -self.refclip_l;
                }
            }
            if self.last_sample_r <= -self.refclip_r {
                if input_sample_r > -self.refclip_r {
                    self.last_sample_r = -self.refclip_r * hardness + input_sample_r * softness;
                } else {
                    self.last_sample_r = -self.refclip_r;
                }
            }
            if input_sample_l > self.refclip_l {
                if self.last_sample_l < self.refclip_l {
                    input_sample_l = self.refclip_l * hardness + self.last_sample_l * softness;
                } else {
                    input_sample_l = self.refclip_l;
                }
            }
            if input_sample_r > self.refclip_r {
                if self.last_sample_r < self.refclip_r {
                    input_sample_r = self.refclip_r * hardness + self.last_sample_r * softness;
                } else {
                    input_sample_r = self.refclip_r;
                }
            }
            if input_sample_l < -self.refclip_l {
                if self.last_sample_l > -self.refclip_l {
                    input_sample_l = -self.refclip_l * hardness + self.last_sample_l * softness;
                } else {
                    input_sample_l = -self.refclip_l;
                }
            }
            if input_sample_r < -self.refclip_r {
                if self.last_sample_r > -self.refclip_r {
                    input_sample_r = -self.refclip_r * hardness + self.last_sample_r * softness;
                } else {
                    input_sample_r = -self.refclip_r;
                }
            }
            self.last_sample_l = input_sample_l;
            self.last_sample_r = input_sample_r;
            match mode {
                1 => {}
                2 => {
                    input_sample_l /= input_gain;
                    input_sample_r /= input_gain;
                }
                3 => {
                    input_sample_l = overshoot_l + highs_l + self.lows_l;
                    input_sample_r = overshoot_r + highs_r + self.lows_r;
                }
                _ => {}
            }
            if input_sample_l > self.refclip_l {
                input_sample_l = self.refclip_l;
            }
            if input_sample_l < -self.refclip_l {
                input_sample_l = -self.refclip_l;
            }
            if input_sample_r > self.refclip_r {
                input_sample_r = self.refclip_r;
            }
            if input_sample_r < -self.refclip_r {
                input_sample_r = -self.refclip_r;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
