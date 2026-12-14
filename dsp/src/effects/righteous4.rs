//! Righteous4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["16", "24", "32"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Righteous4",
    "rsrigk",
    &[
        Parameter::new("LTarget", 0.0)
            .linear(-28.0, -4.0)
            .unit("dB"),
        Parameter::new("BtDepth", 0.0).menu(MODES).unit("bit"),
    ],
);

#[derive(Debug)]
struct State {
    left_sample_a: f64,
    left_sample_b: f64,
    left_sample_c: f64,
    left_sample_d: f64,
    left_sample_e: f64,
    left_sample_f: f64,
    left_sample_g: f64,
    left_sample_h: f64,
    left_sample_i: f64,
    left_sample_j: f64,
    left_sample_k: f64,
    left_sample_l: f64,
    left_sample_m: f64,
    left_sample_n: f64,
    left_sample_o: f64,
    left_sample_p: f64,
    left_sample_q: f64,
    left_sample_r: f64,
    left_sample_s: f64,
    left_sample_t: f64,
    left_sample_u: f64,
    left_sample_v: f64,
    left_sample_w: f64,
    left_sample_x: f64,
    left_sample_y: f64,
    left_sample_z: f64,
    right_sample_a: f64,
    right_sample_b: f64,
    right_sample_c: f64,
    right_sample_d: f64,
    right_sample_e: f64,
    right_sample_f: f64,
    right_sample_g: f64,
    right_sample_h: f64,
    right_sample_i: f64,
    right_sample_j: f64,
    right_sample_k: f64,
    right_sample_l: f64,
    right_sample_m: f64,
    right_sample_n: f64,
    right_sample_o: f64,
    right_sample_p: f64,
    right_sample_q: f64,
    right_sample_r: f64,
    right_sample_s: f64,
    right_sample_t: f64,
    right_sample_u: f64,
    right_sample_v: f64,
    right_sample_w: f64,
    right_sample_x: f64,
    right_sample_y: f64,
    right_sample_z: f64,
    byn_l: [f64; 13],
    noise_shaping_l: f64,
    last_sample_l: f64,
    ii_rsample_l: f64,
    gw_prev_l: f64,
    gw_al: f64,
    gw_bl: f64,
    byn_r: [f64; 13],
    noise_shaping_r: f64,
    last_sample_r: f64,
    ii_rsample_r: f64,
    gw_prev_r: f64,
    gw_ar: f64,
    gw_br: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            left_sample_a: 0.0,
            left_sample_b: 0.0,
            left_sample_c: 0.0,
            left_sample_d: 0.0,
            left_sample_e: 0.0,
            left_sample_f: 0.0,
            left_sample_g: 0.0,
            left_sample_h: 0.0,
            left_sample_i: 0.0,
            left_sample_j: 0.0,
            left_sample_k: 0.0,
            left_sample_l: 0.0,
            left_sample_m: 0.0,
            left_sample_n: 0.0,
            left_sample_o: 0.0,
            left_sample_p: 0.0,
            left_sample_q: 0.0,
            left_sample_r: 0.0,
            left_sample_s: 0.0,
            left_sample_t: 0.0,
            left_sample_u: 0.0,
            left_sample_v: 0.0,
            left_sample_w: 0.0,
            left_sample_x: 0.0,
            left_sample_y: 0.0,
            left_sample_z: 0.0,
            right_sample_a: 0.0,
            right_sample_b: 0.0,
            right_sample_c: 0.0,
            right_sample_d: 0.0,
            right_sample_e: 0.0,
            right_sample_f: 0.0,
            right_sample_g: 0.0,
            right_sample_h: 0.0,
            right_sample_i: 0.0,
            right_sample_j: 0.0,
            right_sample_k: 0.0,
            right_sample_l: 0.0,
            right_sample_m: 0.0,
            right_sample_n: 0.0,
            right_sample_o: 0.0,
            right_sample_p: 0.0,
            right_sample_q: 0.0,
            right_sample_r: 0.0,
            right_sample_s: 0.0,
            right_sample_t: 0.0,
            right_sample_u: 0.0,
            right_sample_v: 0.0,
            right_sample_w: 0.0,
            right_sample_x: 0.0,
            right_sample_y: 0.0,
            right_sample_z: 0.0,
            byn_l: [0.0; 13],
            noise_shaping_l: 0.0,
            last_sample_l: 0.0,
            ii_rsample_l: 0.0,
            gw_prev_l: 0.0,
            gw_al: 0.0,
            gw_bl: 0.0,
            byn_r: [0.0; 13],
            noise_shaping_r: 0.0,
            last_sample_r: 0.0,
            ii_rsample_r: 0.0,
            gw_prev_r: 0.0,
            gw_ar: 0.0,
            gw_br: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.byn_l[0] = 1000.0;
        state.byn_l[1] = 301.0;
        state.byn_l[2] = 176.0;
        state.byn_l[3] = 125.0;
        state.byn_l[4] = 97.0;
        state.byn_l[5] = 79.0;
        state.byn_l[6] = 67.0;
        state.byn_l[7] = 58.0;
        state.byn_l[8] = 51.0;
        state.byn_l[9] = 46.0;
        state.byn_l[10] = 1000.0;
        state.byn_r[0] = 1000.0;
        state.byn_r[1] = 301.0;
        state.byn_r[2] = 176.0;
        state.byn_r[3] = 125.0;
        state.byn_r[4] = 97.0;
        state.byn_r[5] = 79.0;
        state.byn_r[6] = 67.0;
        state.byn_r[7] = 58.0;
        state.byn_r[8] = 51.0;
        state.byn_r[9] = 46.0;
        state.byn_r[10] = 1000.0;
        state
    }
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
        let &[control_l_target, control_bt_depth] = params;
        let overallscale = crate::math::scale(sample_rate);
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let mut ii_rscaleback: f64 = 0.0002597;
        ii_rscaleback /= overallscale;
        ii_rscaleback = 1.0 - ii_rscaleback;
        let mut target = f64::from(control_l_target) * 24.0 - 28.0;
        target += 17.0;
        target = f64::powf(10.0, target / 20.0);
        if target == 0.0 {
            target = 1.0;
        }
        let bit_depth = MODES.index(control_bt_depth) + 1;
        let fusswithscale: f64 = 149940.0;
        let cutofffreq: f64 = 20.0;
        let mut mid_amount: f64 = cutofffreq / fusswithscale;
        mid_amount /= overallscale;
        let midalt_amount: f64 = 1.0 - mid_amount;
        let mut gw_afactor: f64 = 0.718;
        gw_afactor -= overallscale * 0.05;
        let gw_bfactor: f64 = 1.0 - gw_afactor;
        let softness: f64 = 0.2135;
        let hardness: f64 = 1.0 - softness;
        let refclip = f64::powf(10.0, -0.0058888);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);

            input_sample_l /= target;
            input_sample_r /= target;
            self.ii_rsample_l *= ii_rscaleback;
            let secondharmonic_l: f64 =
                f64::sin(2.0 * input_sample_l * input_sample_l * self.ii_rsample_l);
            self.ii_rsample_r *= ii_rscaleback;
            let secondharmonic_r: f64 =
                f64::sin(2.0 * input_sample_r * input_sample_r * self.ii_rsample_r);
            let mut bridgerectifier: f64 = input_sample_l;
            bridgerectifier = bridgerectifier.clamp(-1.2533141373155, 1.2533141373155);
            bridgerectifier = f64::sin(bridgerectifier * f64::abs(bridgerectifier))
                / (if bridgerectifier == 0.0 {
                    1.0
                } else {
                    f64::abs(bridgerectifier)
                });
            if input_sample_l > bridgerectifier {
                self.ii_rsample_l += (input_sample_l - bridgerectifier) * 0.0009;
            }
            if input_sample_l < -bridgerectifier {
                self.ii_rsample_l += (input_sample_l + bridgerectifier) * 0.0009;
            }
            input_sample_l = bridgerectifier;
            bridgerectifier = input_sample_r;
            bridgerectifier = bridgerectifier.clamp(-1.2533141373155, 1.2533141373155);
            bridgerectifier = f64::sin(bridgerectifier * f64::abs(bridgerectifier))
                / (if bridgerectifier == 0.0 {
                    1.0
                } else {
                    f64::abs(bridgerectifier)
                });
            if input_sample_r > bridgerectifier {
                self.ii_rsample_r += (input_sample_r - bridgerectifier) * 0.0009;
            }
            if input_sample_r < -bridgerectifier {
                self.ii_rsample_r += (input_sample_r + bridgerectifier) * 0.0009;
            }
            input_sample_r = bridgerectifier;
            let mut temp_sample: f64 = input_sample_l;
            self.left_sample_a = self.left_sample_a * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_a;
            let mut correction: f64 = self.left_sample_a;
            self.left_sample_b = self.left_sample_b * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_b;
            correction += self.left_sample_b;
            self.left_sample_c = self.left_sample_c * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_c;
            correction += self.left_sample_c;
            self.left_sample_d = self.left_sample_d * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_d;
            correction += self.left_sample_d;
            self.left_sample_e = self.left_sample_e * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_e;
            correction += self.left_sample_e;
            self.left_sample_f = self.left_sample_f * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_f;
            correction += self.left_sample_f;
            self.left_sample_g = self.left_sample_g * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_g;
            correction += self.left_sample_g;
            self.left_sample_h = self.left_sample_h * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_h;
            correction += self.left_sample_h;
            self.left_sample_i = self.left_sample_i * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_i;
            correction += self.left_sample_i;
            self.left_sample_j = self.left_sample_j * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_j;
            correction += self.left_sample_j;
            self.left_sample_k = self.left_sample_k * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_k;
            correction += self.left_sample_k;
            self.left_sample_l = self.left_sample_l * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_l;
            correction += self.left_sample_l;
            self.left_sample_m = self.left_sample_m * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_m;
            correction += self.left_sample_m;
            self.left_sample_n = self.left_sample_n * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_n;
            correction += self.left_sample_n;
            self.left_sample_o = self.left_sample_o * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_o;
            correction += self.left_sample_o;
            self.left_sample_p = self.left_sample_p * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_p;
            correction += self.left_sample_p;
            self.left_sample_q = self.left_sample_q * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_q;
            correction += self.left_sample_q;
            self.left_sample_r = self.left_sample_r * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_r;
            correction += self.left_sample_r;
            self.left_sample_s = self.left_sample_s * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_s;
            correction += self.left_sample_s;
            self.left_sample_t = self.left_sample_t * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_t;
            correction += self.left_sample_t;
            self.left_sample_u = self.left_sample_u * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_u;
            correction += self.left_sample_u;
            self.left_sample_v = self.left_sample_v * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_v;
            correction += self.left_sample_v;
            self.left_sample_w = self.left_sample_w * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_w;
            correction += self.left_sample_w;
            self.left_sample_x = self.left_sample_x * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_x;
            correction += self.left_sample_x;
            self.left_sample_y = self.left_sample_y * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.left_sample_y;
            correction += self.left_sample_y;
            self.left_sample_z = self.left_sample_z * midalt_amount + temp_sample * mid_amount;

            correction += self.left_sample_z;
            correction *= f64::abs(secondharmonic_l);
            correction -= secondharmonic_l * fp_old;
            input_sample_l -= correction;
            if input_sample_l < 0.0 {
                input_sample_l = input_sample_l * fp_new - f64::sin(-input_sample_l) * fp_old;
            }
            input_sample_l *= target;
            self.gw_bl = self.gw_al;
            self.gw_al = {
                temp_sample = input_sample_l - self.gw_prev_l;
                temp_sample
            };
            temp_sample *= gw_afactor;
            temp_sample += self.gw_bl * gw_bfactor;
            correction = input_sample_l - self.gw_prev_l - temp_sample;
            self.gw_prev_l = input_sample_l;
            input_sample_l -= correction;
            temp_sample = input_sample_r;
            self.right_sample_a = self.right_sample_a * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_a;
            correction = self.right_sample_a;
            self.right_sample_b = self.right_sample_b * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_b;
            correction += self.right_sample_b;
            self.right_sample_c = self.right_sample_c * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_c;
            correction += self.right_sample_c;
            self.right_sample_d = self.right_sample_d * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_d;
            correction += self.right_sample_d;
            self.right_sample_e = self.right_sample_e * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_e;
            correction += self.right_sample_e;
            self.right_sample_f = self.right_sample_f * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_f;
            correction += self.right_sample_f;
            self.right_sample_g = self.right_sample_g * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_g;
            correction += self.right_sample_g;
            self.right_sample_h = self.right_sample_h * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_h;
            correction += self.right_sample_h;
            self.right_sample_i = self.right_sample_i * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_i;
            correction += self.right_sample_i;
            self.right_sample_j = self.right_sample_j * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_j;
            correction += self.right_sample_j;
            self.right_sample_k = self.right_sample_k * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_k;
            correction += self.right_sample_k;
            self.right_sample_l = self.right_sample_l * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_l;
            correction += self.right_sample_l;
            self.right_sample_m = self.right_sample_m * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_m;
            correction += self.right_sample_m;
            self.right_sample_n = self.right_sample_n * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_n;
            correction += self.right_sample_n;
            self.right_sample_o = self.right_sample_o * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_o;
            correction += self.right_sample_o;
            self.right_sample_p = self.right_sample_p * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_p;
            correction += self.right_sample_p;
            self.right_sample_q = self.right_sample_q * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_q;
            correction += self.right_sample_q;
            self.right_sample_r = self.right_sample_r * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_r;
            correction += self.right_sample_r;
            self.right_sample_s = self.right_sample_s * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_s;
            correction += self.right_sample_s;
            self.right_sample_t = self.right_sample_t * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_t;
            correction += self.right_sample_t;
            self.right_sample_u = self.right_sample_u * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_u;
            correction += self.right_sample_u;
            self.right_sample_v = self.right_sample_v * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_v;
            correction += self.right_sample_v;
            self.right_sample_w = self.right_sample_w * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_w;
            correction += self.right_sample_w;
            self.right_sample_x = self.right_sample_x * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_x;
            correction += self.right_sample_x;
            self.right_sample_y = self.right_sample_y * midalt_amount + temp_sample * mid_amount;
            temp_sample -= self.right_sample_y;
            correction += self.right_sample_y;
            self.right_sample_z = self.right_sample_z * midalt_amount + temp_sample * mid_amount;

            correction += self.right_sample_z;
            correction *= f64::abs(secondharmonic_r);
            correction -= secondharmonic_r * fp_old;
            input_sample_r -= correction;
            if input_sample_r < 0.0 {
                input_sample_r = input_sample_r * fp_new - f64::sin(-input_sample_r) * fp_old;
            }
            input_sample_r *= target;
            self.gw_br = self.gw_ar;
            self.gw_ar = {
                temp_sample = input_sample_r - self.gw_prev_r;
                temp_sample
            };
            temp_sample *= gw_afactor;
            temp_sample += self.gw_br * gw_bfactor;
            correction = input_sample_r - self.gw_prev_r - temp_sample;
            self.gw_prev_r = input_sample_r;
            input_sample_r -= correction;
            let dry_sample_l: f64 = input_sample_l;
            if self.last_sample_l >= refclip {
                if input_sample_l < refclip {
                    self.last_sample_l = refclip * hardness + input_sample_l * softness;
                } else {
                    self.last_sample_l = refclip;
                }
            }
            if self.last_sample_l <= -refclip {
                if input_sample_l > -refclip {
                    self.last_sample_l = -refclip * hardness + input_sample_l * softness;
                } else {
                    self.last_sample_l = -refclip;
                }
            }
            if input_sample_l > refclip {
                if self.last_sample_l < refclip {
                    input_sample_l = refclip * hardness + self.last_sample_l * softness;
                } else {
                    input_sample_l = refclip;
                }
            }
            if input_sample_l < -refclip {
                if self.last_sample_l > -refclip {
                    input_sample_l = -refclip * hardness + self.last_sample_l * softness;
                } else {
                    input_sample_l = -refclip;
                }
            }
            self.last_sample_l = dry_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if self.last_sample_r >= refclip {
                if input_sample_r < refclip {
                    self.last_sample_r = refclip * hardness + input_sample_r * softness;
                } else {
                    self.last_sample_r = refclip;
                }
            }
            if self.last_sample_r <= -refclip {
                if input_sample_r > -refclip {
                    self.last_sample_r = -refclip * hardness + input_sample_r * softness;
                } else {
                    self.last_sample_r = -refclip;
                }
            }
            if input_sample_r > refclip {
                if self.last_sample_r < refclip {
                    input_sample_r = refclip * hardness + self.last_sample_r * softness;
                } else {
                    input_sample_r = refclip;
                }
            }
            if input_sample_r < -refclip {
                if self.last_sample_r > -refclip {
                    input_sample_r = -refclip * hardness + self.last_sample_r * softness;
                } else {
                    input_sample_r = -refclip;
                }
            }
            self.last_sample_r = dry_sample_r;
            if bit_depth == 3 {
                crate::noise::xorshift(&mut self.noise.left);
                crate::noise::xorshift(&mut self.noise.right);
                if precision.is_single() {
                    crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                    crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
                }
            } else {
                input_sample_l -= self.noise_shaping_l;
                input_sample_r -= self.noise_shaping_r;
                if bit_depth == 2 {
                    input_sample_l *= 8388608.0;
                    input_sample_r *= 8388608.0;
                }
                if bit_depth == 1 {
                    input_sample_l *= 32768.0;
                    input_sample_r *= 32768.0;
                }
                let mut benfordize = f64::floor(input_sample_l);
                while benfordize.is_finite() && benfordize >= 1.0 {
                    benfordize /= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                let mut hotbin_a: i32 = f64::floor(benfordize) as i32;
                let mut total_a: f64 = 0.0;
                if hotbin_a > 0 && hotbin_a < 10 {
                    self.byn_l[hotbin_a as usize] += 1.0;
                    total_a += 301.0 - self.byn_l[1];
                    total_a += 176.0 - self.byn_l[2];
                    total_a += 125.0 - self.byn_l[3];
                    total_a += 97.0 - self.byn_l[4];
                    total_a += 79.0 - self.byn_l[5];
                    total_a += 67.0 - self.byn_l[6];
                    total_a += 58.0 - self.byn_l[7];
                    total_a += 51.0 - self.byn_l[8];
                    total_a += 46.0 - self.byn_l[9];
                    self.byn_l[hotbin_a as usize] -= 1.0;
                } else {
                    hotbin_a = 10;
                }
                benfordize = f64::ceil(input_sample_l);
                while benfordize.is_finite() && benfordize >= 1.0 {
                    benfordize /= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                let mut hotbin_b: i32 = f64::floor(benfordize) as i32;
                let mut total_b: f64 = 0.0;
                if hotbin_b > 0 && hotbin_b < 10 {
                    self.byn_l[hotbin_b as usize] += 1.0;
                    total_b += 301.0 - self.byn_l[1];
                    total_b += 176.0 - self.byn_l[2];
                    total_b += 125.0 - self.byn_l[3];
                    total_b += 97.0 - self.byn_l[4];
                    total_b += 79.0 - self.byn_l[5];
                    total_b += 67.0 - self.byn_l[6];
                    total_b += 58.0 - self.byn_l[7];
                    total_b += 51.0 - self.byn_l[8];
                    total_b += 46.0 - self.byn_l[9];
                    self.byn_l[hotbin_b as usize] -= 1.0;
                } else {
                    hotbin_b = 10;
                }
                if total_a < total_b {
                    self.byn_l[hotbin_a as usize] += 1.0;
                    input_sample_l = f64::floor(input_sample_l);
                } else {
                    self.byn_l[hotbin_b as usize] += 1.0;
                    input_sample_l = f64::ceil(input_sample_l);
                }

                total_a = 1.0;
                self.byn_l[1] /= total_a;
                self.byn_l[2] /= total_a;
                self.byn_l[3] /= total_a;
                self.byn_l[4] /= total_a;
                self.byn_l[5] /= total_a;
                self.byn_l[6] /= total_a;
                self.byn_l[7] /= total_a;
                self.byn_l[8] /= total_a;
                self.byn_l[9] /= total_a;
                self.byn_l[10] /= 2.0;
                benfordize = f64::floor(input_sample_r);
                while benfordize.is_finite() && benfordize >= 1.0 {
                    benfordize /= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                hotbin_a = f64::floor(benfordize) as i32;
                total_a = 0.0;
                if hotbin_a > 0 && hotbin_a < 10 {
                    self.byn_r[hotbin_a as usize] += 1.0;
                    total_a += 301.0 - self.byn_r[1];
                    total_a += 176.0 - self.byn_r[2];
                    total_a += 125.0 - self.byn_r[3];
                    total_a += 97.0 - self.byn_r[4];
                    total_a += 79.0 - self.byn_r[5];
                    total_a += 67.0 - self.byn_r[6];
                    total_a += 58.0 - self.byn_r[7];
                    total_a += 51.0 - self.byn_r[8];
                    total_a += 46.0 - self.byn_r[9];
                    self.byn_r[hotbin_a as usize] -= 1.0;
                } else {
                    hotbin_a = 10;
                }
                benfordize = f64::ceil(input_sample_r);
                while benfordize.is_finite() && benfordize >= 1.0 {
                    benfordize /= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                if benfordize < 1.0 {
                    benfordize *= 10.0;
                }
                hotbin_b = f64::floor(benfordize) as i32;
                total_b = 0.0;
                if hotbin_b > 0 && hotbin_b < 10 {
                    self.byn_r[hotbin_b as usize] += 1.0;
                    total_b += 301.0 - self.byn_r[1];
                    total_b += 176.0 - self.byn_r[2];
                    total_b += 125.0 - self.byn_r[3];
                    total_b += 97.0 - self.byn_r[4];
                    total_b += 79.0 - self.byn_r[5];
                    total_b += 67.0 - self.byn_r[6];
                    total_b += 58.0 - self.byn_r[7];
                    total_b += 51.0 - self.byn_r[8];
                    total_b += 46.0 - self.byn_r[9];
                    self.byn_r[hotbin_b as usize] -= 1.0;
                } else {
                    hotbin_b = 10;
                }
                if total_a < total_b {
                    self.byn_r[hotbin_a as usize] += 1.0;
                    input_sample_r = f64::floor(input_sample_r);
                } else {
                    self.byn_r[hotbin_b as usize] += 1.0;
                    input_sample_r = f64::ceil(input_sample_r);
                }

                total_a = 1.0;
                self.byn_r[1] /= total_a;
                self.byn_r[2] /= total_a;
                self.byn_r[3] /= total_a;
                self.byn_r[4] /= total_a;
                self.byn_r[5] /= total_a;
                self.byn_r[6] /= total_a;
                self.byn_r[7] /= total_a;
                self.byn_r[8] /= total_a;
                self.byn_r[9] /= total_a;
                self.byn_r[10] /= 2.0;
                if bit_depth == 2 {
                    input_sample_l /= 8388608.0;
                    input_sample_r /= 8388608.0;
                }
                if bit_depth == 1 {
                    input_sample_l /= 32768.0;
                    input_sample_r /= 32768.0;
                }
                self.noise_shaping_l += input_sample_l - dry_sample_l;
                self.noise_shaping_r += input_sample_r - dry_sample_r;
            }
            if input_sample_l > refclip {
                input_sample_l = refclip;
            }
            if input_sample_l < -refclip {
                input_sample_l = -refclip;
            }
            if input_sample_r > refclip {
                input_sample_r = refclip;
            }
            if input_sample_r < -refclip {
                input_sample_r = -refclip;
            }
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
