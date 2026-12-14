//! Ditherbox · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&[
    "Trunc 16",
    "Flat 16",
    "TPDF 16",
    "Paul 16",
    "DbPaul 16",
    "Tape 16",
    "HiGloss 16",
    "Vinyl 16",
    "Spatial 16",
    "Natural 16",
    "NJAD 16",
    "Trunc 24",
    "Flat 24",
    "TPDF 24",
    "Paul 24",
    "DbPaul 24",
    "Tape 24",
    "HiGloss 24",
    "Vinyl 24",
    "Spatial 24",
    "Natural 24",
    "NJAD 24",
    "SlewOnly",
    "SubsOnly",
    "Silhouette",
]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ditherbox",
    "rsdith",
    &[Parameter::new("Type", 0.86).menu(MODES)],
);

#[derive(Debug)]
struct State {
    byn_l: [f64; 13],
    byn_r: [f64; 13],
    noise_shaping_l: f64,
    noise_shaping_r: f64,
    contingent_err_l: f64,
    contingent_err_r: f64,
    current_dither_l: f64,
    current_dither_r: f64,
    position: i32,
    flip: bool,
    ns_odd_l: f64,
    prev_l: f64,
    ns_l: [f64; 16],
    ns_odd_r: f64,
    prev_r: f64,
    ns_r: [f64; 16],
    last_sample_l: f64,
    out_sample_l: f64,
    last_sample_r: f64,
    out_sample_r: f64,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_cl: f64,
    iir_sample_dl: f64,
    iir_sample_el: f64,
    iir_sample_fl: f64,
    iir_sample_gl: f64,
    iir_sample_hl: f64,
    iir_sample_il: f64,
    iir_sample_jl: f64,
    iir_sample_kl: f64,
    iir_sample_ll: f64,
    iir_sample_ml: f64,
    iir_sample_nl: f64,
    iir_sample_ol: f64,
    iir_sample_pl: f64,
    iir_sample_ql: f64,
    iir_sample_rl: f64,
    iir_sample_sl: f64,
    iir_sample_tl: f64,
    iir_sample_ul: f64,
    iir_sample_vl: f64,
    iir_sample_wl: f64,
    iir_sample_xl: f64,
    iir_sample_yl: f64,
    iir_sample_zl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    iir_sample_er: f64,
    iir_sample_fr: f64,
    iir_sample_gr: f64,
    iir_sample_hr: f64,
    iir_sample_ir: f64,
    iir_sample_jr: f64,
    iir_sample_kr: f64,
    iir_sample_lr: f64,
    iir_sample_mr: f64,
    iir_sample_nr: f64,
    iir_sample_or: f64,
    iir_sample_pr: f64,
    iir_sample_qr: f64,
    iir_sample_rr: f64,
    iir_sample_sr: f64,
    iir_sample_tr: f64,
    iir_sample_ur: f64,
    iir_sample_vr: f64,
    iir_sample_wr: f64,
    iir_sample_xr: f64,
    iir_sample_yr: f64,
    iir_sample_zr: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            byn_l: [0.0; 13],
            byn_r: [0.0; 13],
            noise_shaping_l: 0.0,
            noise_shaping_r: 0.0,
            contingent_err_l: 0.0,
            contingent_err_r: 0.0,
            current_dither_l: 0.0,
            current_dither_r: 0.0,
            position: 99999999,
            flip: false,
            ns_odd_l: 0.0,
            prev_l: 0.0,
            ns_l: [0.0; 16],
            ns_odd_r: 0.0,
            prev_r: 0.0,
            ns_r: [0.0; 16],
            last_sample_l: 0.0,
            out_sample_l: 0.0,
            last_sample_r: 0.0,
            out_sample_r: 0.0,
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_cl: 0.0,
            iir_sample_dl: 0.0,
            iir_sample_el: 0.0,
            iir_sample_fl: 0.0,
            iir_sample_gl: 0.0,
            iir_sample_hl: 0.0,
            iir_sample_il: 0.0,
            iir_sample_jl: 0.0,
            iir_sample_kl: 0.0,
            iir_sample_ll: 0.0,
            iir_sample_ml: 0.0,
            iir_sample_nl: 0.0,
            iir_sample_ol: 0.0,
            iir_sample_pl: 0.0,
            iir_sample_ql: 0.0,
            iir_sample_rl: 0.0,
            iir_sample_sl: 0.0,
            iir_sample_tl: 0.0,
            iir_sample_ul: 0.0,
            iir_sample_vl: 0.0,
            iir_sample_wl: 0.0,
            iir_sample_xl: 0.0,
            iir_sample_yl: 0.0,
            iir_sample_zl: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            iir_sample_cr: 0.0,
            iir_sample_dr: 0.0,
            iir_sample_er: 0.0,
            iir_sample_fr: 0.0,
            iir_sample_gr: 0.0,
            iir_sample_hr: 0.0,
            iir_sample_ir: 0.0,
            iir_sample_jr: 0.0,
            iir_sample_kr: 0.0,
            iir_sample_lr: 0.0,
            iir_sample_mr: 0.0,
            iir_sample_nr: 0.0,
            iir_sample_or: 0.0,
            iir_sample_pr: 0.0,
            iir_sample_qr: 0.0,
            iir_sample_rr: 0.0,
            iir_sample_sr: 0.0,
            iir_sample_tr: 0.0,
            iir_sample_ur: 0.0,
            iir_sample_vr: 0.0,
            iir_sample_wr: 0.0,
            iir_sample_xr: 0.0,
            iir_sample_yr: 0.0,
            iir_sample_zr: 0.0,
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
        state.ns_l[0] = 0.0;
        state.ns_l[1] = 0.0;
        state.ns_l[2] = 0.0;
        state.ns_l[3] = 0.0;
        state.ns_l[4] = 0.0;
        state.ns_l[5] = 0.0;
        state.ns_l[6] = 0.0;
        state.ns_l[7] = 0.0;
        state.ns_l[8] = 0.0;
        state.ns_l[9] = 0.0;
        state.ns_l[10] = 0.0;
        state.ns_l[11] = 0.0;
        state.ns_l[12] = 0.0;
        state.ns_l[13] = 0.0;
        state.ns_l[14] = 0.0;
        state.ns_l[15] = 0.0;
        state.ns_r[0] = 0.0;
        state.ns_r[1] = 0.0;
        state.ns_r[2] = 0.0;
        state.ns_r[3] = 0.0;
        state.ns_r[4] = 0.0;
        state.ns_r[5] = 0.0;
        state.ns_r[6] = 0.0;
        state.ns_r[7] = 0.0;
        state.ns_r[8] = 0.0;
        state.ns_r[9] = 0.0;
        state.ns_r[10] = 0.0;
        state.ns_r[11] = 0.0;
        state.ns_r[12] = 0.0;
        state.ns_r[13] = 0.0;
        state.ns_r[14] = 0.0;
        state.ns_r[15] = 0.0;
        state
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_type_val = params[0];
        let mut dtype = MODES.index(control_type_val) as i32 + 1;
        let overallscale = crate::math::scale(sample_rate);
        let mut iir_amount: f64 = 2250.0 / 44100.0;
        let gaintarget: f64 = 1.42;
        let mut gain: f64;
        iir_amount /= overallscale;
        let alt_amount: f64 = 1.0 - iir_amount;
        let mut output_sample_l: f64;
        let mut output_sample_r: f64;
        let mut silhouette: f64;
        let mut smoother: f64;
        let mut bridgerectifier: f64;
        let mut benfordize: f64;
        let mut hotbin_a: i32;
        let mut hotbin_b: i32;
        let mut total_a: f64;
        let mut total_b: f64;
        let mut contingent_rnd: f64;
        let mut abs_sample: f64;
        let mut contingent: f64;
        let randy_constant: f64 = 1.618033988749895;
        let omega_constant: f64 = 0.5671432904097838;
        let exp_constant: f64 = 0.06598803584531254;
        let trim: f64 = 2.302585092994046;
        let mut high_res: bool = false;
        let mut dithering: bool = true;
        if dtype > 11 {
            high_res = true;
            dtype = i32::wrapping_sub(dtype, 11);
        }
        if dtype > 11 {
            dithering = false;
            high_res = false;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if dtype == 8 {
                input_sample_l -= self.noise_shaping_l;
                input_sample_r -= self.noise_shaping_r;
            }
            if dithering {
                input_sample_l *= 32768.0;
                input_sample_r *= 32768.0;
            }
            if high_res {
                input_sample_l *= 256.0;
                input_sample_r *= 256.0;
            }
            match dtype {
                1 => {
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r = f64::floor(input_sample_r);
                }
                2 => {
                    input_sample_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    input_sample_l -= 0.5;
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    input_sample_r -= 0.5;
                    input_sample_r = f64::floor(input_sample_r);
                }
                3 => {
                    input_sample_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.left);
                    input_sample_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    input_sample_l -= 1.0;
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.right);
                    input_sample_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    input_sample_r -= 1.0;
                    input_sample_r = f64::floor(input_sample_r);
                }
                4 => {
                    self.current_dither_l = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    input_sample_l += self.current_dither_l;
                    input_sample_l -= self.last_sample_l;
                    input_sample_l = f64::floor(input_sample_l);
                    self.last_sample_l = self.current_dither_l;
                    self.current_dither_r = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    input_sample_r += self.current_dither_r;
                    input_sample_r -= self.last_sample_r;
                    input_sample_r = f64::floor(input_sample_r);
                    self.last_sample_r = self.current_dither_r;
                }
                5 => {
                    self.ns_l[9] = self.ns_l[8];
                    self.ns_l[8] = self.ns_l[7];
                    self.ns_l[7] = self.ns_l[6];
                    self.ns_l[6] = self.ns_l[5];
                    self.ns_l[5] = self.ns_l[4];
                    self.ns_l[4] = self.ns_l[3];
                    self.ns_l[3] = self.ns_l[2];
                    self.ns_l[2] = self.ns_l[1];
                    self.ns_l[1] = self.ns_l[0];
                    self.ns_l[0] = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    self.current_dither_l = self.ns_l[0] * 0.061;
                    self.current_dither_l -= self.ns_l[1] * 0.11;
                    self.current_dither_l += self.ns_l[8] * 0.126;
                    self.current_dither_l -= self.ns_l[7] * 0.23;
                    self.current_dither_l += self.ns_l[2] * 0.25;
                    self.current_dither_l -= self.ns_l[3] * 0.43;
                    self.current_dither_l += self.ns_l[6] * 0.5;
                    self.current_dither_l -= self.ns_l[5];
                    self.current_dither_l += self.ns_l[4];
                    input_sample_l += self.current_dither_l;
                    input_sample_l = f64::floor(input_sample_l);
                    self.ns_r[9] = self.ns_r[8];
                    self.ns_r[8] = self.ns_r[7];
                    self.ns_r[7] = self.ns_r[6];
                    self.ns_r[6] = self.ns_r[5];
                    self.ns_r[5] = self.ns_r[4];
                    self.ns_r[4] = self.ns_r[3];
                    self.ns_r[3] = self.ns_r[2];
                    self.ns_r[2] = self.ns_r[1];
                    self.ns_r[1] = self.ns_r[0];
                    self.ns_r[0] = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    self.current_dither_r = self.ns_r[0] * 0.061;
                    self.current_dither_r -= self.ns_r[1] * 0.11;
                    self.current_dither_r += self.ns_r[8] * 0.126;
                    self.current_dither_r -= self.ns_r[7] * 0.23;
                    self.current_dither_r += self.ns_r[2] * 0.25;
                    self.current_dither_r -= self.ns_r[3] * 0.43;
                    self.current_dither_r += self.ns_r[6] * 0.5;
                    self.current_dither_r -= self.ns_r[5];
                    self.current_dither_r += self.ns_r[4];
                    input_sample_r += self.current_dither_r;
                    input_sample_r = f64::floor(input_sample_r);
                }
                6 => {
                    self.current_dither_l = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    self.current_dither_r = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    input_sample_l += self.current_dither_l;
                    input_sample_r += self.current_dither_r;
                    input_sample_l -= self.ns_l[4];
                    input_sample_r -= self.ns_r[4];
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r = f64::floor(input_sample_r);
                    self.ns_l[4] = self.ns_l[3];
                    self.ns_l[3] = self.ns_l[2];
                    self.ns_l[2] = self.ns_l[1];
                    self.ns_l[1] = self.current_dither_l;
                    self.ns_r[4] = self.ns_r[3];
                    self.ns_r[3] = self.ns_r[2];
                    self.ns_r[2] = self.ns_r[1];
                    self.ns_r[1] = self.current_dither_r;
                }
                7 => {
                    self.position = i32::wrapping_add(self.position, 1);
                    hotbin_a = i32::wrapping_mul(self.position, self.position);
                    hotbin_a %= 170003;
                    hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
                    hotbin_a %= 17011;
                    hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
                    hotbin_a %= 1709;
                    hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
                    hotbin_a %= 173;
                    hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
                    hotbin_a %= 17;
                    hotbin_a = (f64::from(hotbin_a) * (0.0635)) as i32;
                    if self.flip {
                        hotbin_a = -hotbin_a;
                    }
                    input_sample_l += f64::from(hotbin_a);
                    input_sample_r += f64::from(hotbin_a);
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r = f64::floor(input_sample_r);
                }
                8 => {
                    abs_sample = f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[0] += abs_sample;
                    self.ns_l[0] /= 2.0;
                    abs_sample -= self.ns_l[0];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[1] += abs_sample;
                    self.ns_l[1] /= 2.0;
                    abs_sample -= self.ns_l[1];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[2] += abs_sample;
                    self.ns_l[2] /= 2.0;
                    abs_sample -= self.ns_l[2];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[3] += abs_sample;
                    self.ns_l[3] /= 2.0;
                    abs_sample -= self.ns_l[3];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[4] += abs_sample;
                    self.ns_l[4] /= 2.0;
                    abs_sample -= self.ns_l[4];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[5] += abs_sample;
                    self.ns_l[5] /= 2.0;
                    abs_sample -= self.ns_l[5];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[6] += abs_sample;
                    self.ns_l[6] /= 2.0;
                    abs_sample -= self.ns_l[6];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[7] += abs_sample;
                    self.ns_l[7] /= 2.0;
                    abs_sample -= self.ns_l[7];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[8] += abs_sample;
                    self.ns_l[8] /= 2.0;
                    abs_sample -= self.ns_l[8];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[9] += abs_sample;
                    self.ns_l[9] /= 2.0;
                    abs_sample -= self.ns_l[9];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[10] += abs_sample;
                    self.ns_l[10] /= 2.0;
                    abs_sample -= self.ns_l[10];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[11] += abs_sample;
                    self.ns_l[11] /= 2.0;
                    abs_sample -= self.ns_l[11];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[12] += abs_sample;
                    self.ns_l[12] /= 2.0;
                    abs_sample -= self.ns_l[12];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[13] += abs_sample;
                    self.ns_l[13] /= 2.0;
                    abs_sample -= self.ns_l[13];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[14] += abs_sample;
                    self.ns_l[14] /= 2.0;
                    abs_sample -= self.ns_l[14];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    self.ns_l[15] += abs_sample;
                    self.ns_l[15] /= 2.0;
                    abs_sample -= self.ns_l[15];
                    abs_sample += input_sample_l;
                    if self.ns_odd_l > 0.0 {
                        self.ns_odd_l -= 0.97;
                    }
                    if self.ns_odd_l < 0.0 {
                        self.ns_odd_l += 0.97;
                    }
                    self.ns_odd_l -= self.ns_odd_l * self.ns_odd_l * self.ns_odd_l * 0.475;
                    self.ns_odd_l += self.prev_l;
                    abs_sample += self.ns_odd_l * 0.475;
                    self.prev_l = f64::floor(abs_sample) - input_sample_l;
                    input_sample_l = f64::floor(abs_sample);
                    abs_sample = f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[0] += abs_sample;
                    self.ns_r[0] /= 2.0;
                    abs_sample -= self.ns_r[0];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[1] += abs_sample;
                    self.ns_r[1] /= 2.0;
                    abs_sample -= self.ns_r[1];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[2] += abs_sample;
                    self.ns_r[2] /= 2.0;
                    abs_sample -= self.ns_r[2];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[3] += abs_sample;
                    self.ns_r[3] /= 2.0;
                    abs_sample -= self.ns_r[3];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[4] += abs_sample;
                    self.ns_r[4] /= 2.0;
                    abs_sample -= self.ns_r[4];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[5] += abs_sample;
                    self.ns_r[5] /= 2.0;
                    abs_sample -= self.ns_r[5];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[6] += abs_sample;
                    self.ns_r[6] /= 2.0;
                    abs_sample -= self.ns_r[6];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[7] += abs_sample;
                    self.ns_r[7] /= 2.0;
                    abs_sample -= self.ns_r[7];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[8] += abs_sample;
                    self.ns_r[8] /= 2.0;
                    abs_sample -= self.ns_r[8];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[9] += abs_sample;
                    self.ns_r[9] /= 2.0;
                    abs_sample -= self.ns_r[9];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[10] += abs_sample;
                    self.ns_r[10] /= 2.0;
                    abs_sample -= self.ns_r[10];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[11] += abs_sample;
                    self.ns_r[11] /= 2.0;
                    abs_sample -= self.ns_r[11];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[12] += abs_sample;
                    self.ns_r[12] /= 2.0;
                    abs_sample -= self.ns_r[12];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[13] += abs_sample;
                    self.ns_r[13] /= 2.0;
                    abs_sample -= self.ns_r[13];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[14] += abs_sample;
                    self.ns_r[14] /= 2.0;
                    abs_sample -= self.ns_r[14];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    self.ns_r[15] += abs_sample;
                    self.ns_r[15] /= 2.0;
                    abs_sample -= self.ns_r[15];
                    abs_sample += input_sample_r;
                    if self.ns_odd_r > 0.0 {
                        self.ns_odd_r -= 0.97;
                    }
                    if self.ns_odd_r < 0.0 {
                        self.ns_odd_r += 0.97;
                    }
                    self.ns_odd_r -= self.ns_odd_r * self.ns_odd_r * self.ns_odd_r * 0.475;
                    self.ns_odd_r += self.prev_r;
                    abs_sample += self.ns_odd_r * 0.475;
                    self.prev_r = f64::floor(abs_sample) - input_sample_r;
                    input_sample_r = f64::floor(abs_sample);
                }
                9 => {
                    if input_sample_l > 0.0 {
                        input_sample_l += 0.383;
                    }
                    if input_sample_l < 0.0 {
                        input_sample_l -= 0.383;
                    }
                    if input_sample_r > 0.0 {
                        input_sample_r += 0.383;
                    }
                    if input_sample_r < 0.0 {
                        input_sample_r -= 0.383;
                    }
                    contingent_rnd = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.left);
                    contingent_rnd += f64::from(self.noise.left) / crate::noise::UINT_MAX - 1.0;
                    contingent_rnd *= randy_constant;
                    contingent_rnd -= self.contingent_err_l * omega_constant;
                    abs_sample = f64::abs(input_sample_l);
                    self.contingent_err_l = abs_sample - f64::floor(abs_sample);
                    contingent = self.contingent_err_l * 2.0;
                    if contingent > 1.0 {
                        contingent = (-contingent + 2.0) * omega_constant + exp_constant;
                    } else {
                        contingent = contingent * omega_constant + exp_constant;
                    }
                    if self.flip {
                        contingent_rnd = contingent_rnd * (1.0 - contingent) + contingent + 0.5;
                    } else {
                        contingent_rnd = contingent_rnd * (1.0 - contingent) - contingent + 0.5;
                    }
                    input_sample_l += contingent_rnd * contingent;
                    input_sample_l = f64::floor(input_sample_l);
                    contingent_rnd = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.right);
                    contingent_rnd += f64::from(self.noise.right) / crate::noise::UINT_MAX - 1.0;
                    contingent_rnd *= randy_constant;
                    contingent_rnd -= self.contingent_err_r * omega_constant;
                    abs_sample = f64::abs(input_sample_r);
                    self.contingent_err_r = abs_sample - f64::floor(abs_sample);
                    contingent = self.contingent_err_r * 2.0;
                    if contingent > 1.0 {
                        contingent = (-contingent + 2.0) * omega_constant + exp_constant;
                    } else {
                        contingent = contingent * omega_constant + exp_constant;
                    }
                    if self.flip {
                        contingent_rnd = contingent_rnd * (1.0 - contingent) + contingent + 0.5;
                    } else {
                        contingent_rnd = contingent_rnd * (1.0 - contingent) - contingent + 0.5;
                    }
                    input_sample_r += contingent_rnd * contingent;
                    input_sample_r = f64::floor(input_sample_r);
                }
                10 => {
                    if input_sample_l > 0.0 {
                        input_sample_l += 0.3333333333;
                    }
                    if input_sample_l < 0.0 {
                        input_sample_l -= 0.3333333333;
                    }
                    input_sample_l +=
                        f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.6666666666;
                    if input_sample_r > 0.0 {
                        input_sample_r += 0.3333333333;
                    }
                    if input_sample_r < 0.0 {
                        input_sample_r -= 0.3333333333;
                    }
                    input_sample_r +=
                        f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.6666666666;
                    benfordize = f64::floor(input_sample_l);
                    while benfordize.is_finite() && benfordize >= 1.0 {
                        benfordize /= 10.0;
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
                    hotbin_b = f64::floor(benfordize) as i32;
                    total_b = 0.0;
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
                }
                11 => {
                    benfordize = f64::floor(input_sample_l);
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
                    hotbin_b = f64::floor(benfordize) as i32;
                    total_b = 0.0;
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
                }
                12 => {
                    output_sample_l = (input_sample_l - self.last_sample_l) * trim;
                    output_sample_r = (input_sample_r - self.last_sample_r) * trim;
                    self.last_sample_l = input_sample_l;
                    self.last_sample_r = input_sample_r;
                    if output_sample_l > 1.0 {
                        output_sample_l = 1.0;
                    }
                    if output_sample_r > 1.0 {
                        output_sample_r = 1.0;
                    }
                    if output_sample_l < -1.0 {
                        output_sample_l = -1.0;
                    }
                    if output_sample_r < -1.0 {
                        output_sample_r = -1.0;
                    }
                    input_sample_l = output_sample_l;
                    input_sample_r = output_sample_r;
                }
                13 => {
                    gain = gaintarget;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    self.iir_sample_al =
                        self.iir_sample_al * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_al;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_bl =
                        self.iir_sample_bl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_bl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_cl =
                        self.iir_sample_cl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_cl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_dl =
                        self.iir_sample_dl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_dl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_el =
                        self.iir_sample_el * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_el;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_fl =
                        self.iir_sample_fl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_fl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_gl =
                        self.iir_sample_gl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_gl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_hl =
                        self.iir_sample_hl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_hl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_il =
                        self.iir_sample_il * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_il;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_jl =
                        self.iir_sample_jl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_jl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_kl =
                        self.iir_sample_kl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_kl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ll =
                        self.iir_sample_ll * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ll;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ml =
                        self.iir_sample_ml * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ml;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_nl =
                        self.iir_sample_nl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_nl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ol =
                        self.iir_sample_ol * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ol;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_pl =
                        self.iir_sample_pl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_pl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ql =
                        self.iir_sample_ql * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ql;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_rl =
                        self.iir_sample_rl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_rl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_sl =
                        self.iir_sample_sl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_sl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_tl =
                        self.iir_sample_tl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_tl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ul =
                        self.iir_sample_ul * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ul;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_vl =
                        self.iir_sample_vl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_vl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_wl =
                        self.iir_sample_wl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_wl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_xl =
                        self.iir_sample_xl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_xl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_yl =
                        self.iir_sample_yl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_yl;
                    input_sample_l *= gain;

                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_zl =
                        self.iir_sample_zl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_zl;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    gain = gaintarget;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    self.iir_sample_ar =
                        self.iir_sample_ar * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ar;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_br =
                        self.iir_sample_br * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_br;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_cr =
                        self.iir_sample_cr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_cr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_dr =
                        self.iir_sample_dr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_dr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_er =
                        self.iir_sample_er * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_er;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_fr =
                        self.iir_sample_fr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_fr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_gr =
                        self.iir_sample_gr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_gr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_hr =
                        self.iir_sample_hr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_hr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ir =
                        self.iir_sample_ir * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ir;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_jr =
                        self.iir_sample_jr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_jr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_kr =
                        self.iir_sample_kr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_kr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_lr =
                        self.iir_sample_lr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_lr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_mr =
                        self.iir_sample_mr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_mr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_nr =
                        self.iir_sample_nr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_nr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_or =
                        self.iir_sample_or * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_or;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_pr =
                        self.iir_sample_pr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_pr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_qr =
                        self.iir_sample_qr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_qr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_rr =
                        self.iir_sample_rr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_rr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_sr =
                        self.iir_sample_sr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_sr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_tr =
                        self.iir_sample_tr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_tr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ur =
                        self.iir_sample_ur * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ur;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_vr =
                        self.iir_sample_vr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_vr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_wr =
                        self.iir_sample_wr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_wr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_xr =
                        self.iir_sample_xr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_xr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_yr =
                        self.iir_sample_yr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_yr;
                    input_sample_r *= gain;

                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_zr =
                        self.iir_sample_zr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_zr;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                }
                14 => {
                    bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                    if input_sample_l > 0.0 {
                        input_sample_l = bridgerectifier;
                    } else {
                        input_sample_l = -bridgerectifier;
                    }
                    silhouette = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.left);
                    silhouette -= 0.5;
                    silhouette *= 2.0;
                    silhouette *= f64::abs(input_sample_l);
                    smoother = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    smoother -= 0.5;
                    smoother *= 2.0;
                    smoother *= f64::abs(self.last_sample_l);
                    self.last_sample_l = input_sample_l;
                    silhouette += smoother;
                    bridgerectifier = f64::abs(silhouette) * 1.57079633;
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    bridgerectifier = f64::sin(bridgerectifier);
                    if silhouette > 0.0 {
                        silhouette = bridgerectifier;
                    } else {
                        silhouette = -bridgerectifier;
                    }
                    input_sample_l = (silhouette + self.out_sample_l) / 2.0;
                    self.out_sample_l = silhouette;
                    bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                    if input_sample_r > 0.0 {
                        input_sample_r = bridgerectifier;
                    } else {
                        input_sample_r = -bridgerectifier;
                    }
                    silhouette = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.right);
                    silhouette -= 0.5;
                    silhouette *= 2.0;
                    silhouette *= f64::abs(input_sample_r);
                    smoother = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    smoother -= 0.5;
                    smoother *= 2.0;
                    smoother *= f64::abs(self.last_sample_r);
                    self.last_sample_r = input_sample_r;
                    silhouette += smoother;
                    bridgerectifier = f64::abs(silhouette) * 1.57079633;
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    bridgerectifier = f64::sin(bridgerectifier);
                    if silhouette > 0.0 {
                        silhouette = bridgerectifier;
                    } else {
                        silhouette = -bridgerectifier;
                    }
                    input_sample_r = (silhouette + self.out_sample_r) / 2.0;
                    self.out_sample_r = silhouette;
                }
                _ => {}
            }
            self.flip = !self.flip;
            if high_res {
                input_sample_l /= 256.0;
                input_sample_r /= 256.0;
            }
            if dithering {
                input_sample_l /= 32768.0;
                input_sample_r /= 32768.0;
            }
            if dtype == 8 {
                self.noise_shaping_l += input_sample_l - dry_sample_l;
                self.noise_shaping_r += input_sample_r - dry_sample_r;
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_type_val = params[0];
        let mut dtype = MODES.index(control_type_val) as i32 + 1;
        let overallscale = crate::math::scale(sample_rate);
        let mut iir_amount: f64 = 2250.0 / 44100.0;
        let gaintarget: f64 = 1.42;
        let mut gain: f64;
        iir_amount /= overallscale;
        let alt_amount: f64 = 1.0 - iir_amount;
        let mut output_sample_l: f64;
        let mut output_sample_r: f64;
        let mut silhouette: f64;
        let mut smoother: f64;
        let mut bridgerectifier: f64;
        let mut benfordize: f64;
        let mut hotbin_a: i32;
        let mut hotbin_b: i32;
        let mut total_a: f64;
        let mut total_b: f64;
        let mut contingent_rnd: f64;
        let mut abs_sample: f64;
        let mut contingent: f64;
        let randy_constant: f64 = 1.618033988749895;
        let omega_constant: f64 = 0.5671432904097838;
        let exp_constant: f64 = 0.06598803584531254;
        let trim: f64 = 2.302585092994046;
        let mut high_res: bool = false;
        let mut dithering: bool = true;
        if dtype > 11 {
            high_res = true;
            dtype = i32::wrapping_sub(dtype, 11);
        }
        if dtype > 11 {
            dithering = false;
            high_res = false;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f32 = input_sample_l as f32;
            let dry_sample_r: f32 = input_sample_r as f32;
            if dtype == 8 {
                input_sample_l -= self.noise_shaping_l;
                input_sample_r -= self.noise_shaping_r;
            }
            if dithering {
                input_sample_l *= 32768.0;
                input_sample_r *= 32768.0;
            }
            if high_res {
                input_sample_l *= 256.0;
                input_sample_r *= 256.0;
            }
            match dtype {
                1 => {
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r = f64::floor(input_sample_r);
                }
                2 => {
                    input_sample_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    input_sample_l -= 0.5;
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    input_sample_r -= 0.5;
                    input_sample_r = f64::floor(input_sample_r);
                }
                3 => {
                    input_sample_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.left);
                    input_sample_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    input_sample_l -= 1.0;
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.right);
                    input_sample_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    input_sample_r -= 1.0;
                    input_sample_r = f64::floor(input_sample_r);
                }
                4 => {
                    self.current_dither_l = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    input_sample_l += self.current_dither_l;
                    input_sample_l -= self.last_sample_l;
                    input_sample_l = f64::floor(input_sample_l);
                    self.last_sample_l = self.current_dither_l;
                    self.current_dither_r = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    input_sample_r += self.current_dither_r;
                    input_sample_r -= self.last_sample_r;
                    input_sample_r = f64::floor(input_sample_r);
                    self.last_sample_r = self.current_dither_r;
                }
                5 => {
                    self.ns_l[9] = self.ns_l[8];
                    self.ns_l[8] = self.ns_l[7];
                    self.ns_l[7] = self.ns_l[6];
                    self.ns_l[6] = self.ns_l[5];
                    self.ns_l[5] = self.ns_l[4];
                    self.ns_l[4] = self.ns_l[3];
                    self.ns_l[3] = self.ns_l[2];
                    self.ns_l[2] = self.ns_l[1];
                    self.ns_l[1] = self.ns_l[0];
                    self.ns_l[0] = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    self.current_dither_l = self.ns_l[0] * 0.061;
                    self.current_dither_l -= self.ns_l[1] * 0.11;
                    self.current_dither_l += self.ns_l[8] * 0.126;
                    self.current_dither_l -= self.ns_l[7] * 0.23;
                    self.current_dither_l += self.ns_l[2] * 0.25;
                    self.current_dither_l -= self.ns_l[3] * 0.43;
                    self.current_dither_l += self.ns_l[6] * 0.5;
                    self.current_dither_l -= self.ns_l[5];
                    self.current_dither_l += self.ns_l[4];
                    input_sample_l += self.current_dither_l;
                    input_sample_l = f64::floor(input_sample_l);
                    self.ns_r[9] = self.ns_r[8];
                    self.ns_r[8] = self.ns_r[7];
                    self.ns_r[7] = self.ns_r[6];
                    self.ns_r[6] = self.ns_r[5];
                    self.ns_r[5] = self.ns_r[4];
                    self.ns_r[4] = self.ns_r[3];
                    self.ns_r[3] = self.ns_r[2];
                    self.ns_r[2] = self.ns_r[1];
                    self.ns_r[1] = self.ns_r[0];
                    self.ns_r[0] = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    self.current_dither_r = self.ns_r[0] * 0.061;
                    self.current_dither_r -= self.ns_r[1] * 0.11;
                    self.current_dither_r += self.ns_r[8] * 0.126;
                    self.current_dither_r -= self.ns_r[7] * 0.23;
                    self.current_dither_r += self.ns_r[2] * 0.25;
                    self.current_dither_r -= self.ns_r[3] * 0.43;
                    self.current_dither_r += self.ns_r[6] * 0.5;
                    self.current_dither_r -= self.ns_r[5];
                    self.current_dither_r += self.ns_r[4];
                    input_sample_r += self.current_dither_r;
                    input_sample_r = f64::floor(input_sample_r);
                }
                6 => {
                    self.current_dither_l = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    self.current_dither_r = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    input_sample_l += self.current_dither_l;
                    input_sample_r += self.current_dither_r;
                    input_sample_l -= self.ns_l[4];
                    input_sample_r -= self.ns_r[4];
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r = f64::floor(input_sample_r);
                    self.ns_l[4] = self.ns_l[3];
                    self.ns_l[3] = self.ns_l[2];
                    self.ns_l[2] = self.ns_l[1];
                    self.ns_l[1] = self.current_dither_l;
                    self.ns_r[4] = self.ns_r[3];
                    self.ns_r[3] = self.ns_r[2];
                    self.ns_r[2] = self.ns_r[1];
                    self.ns_r[1] = self.current_dither_r;
                }
                7 => {
                    self.position = i32::wrapping_add(self.position, 1);
                    hotbin_a = i32::wrapping_mul(self.position, self.position);
                    hotbin_a %= 170003;
                    hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
                    hotbin_a %= 17011;
                    hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
                    hotbin_a %= 1709;
                    hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
                    hotbin_a %= 173;
                    hotbin_a = i32::wrapping_mul(hotbin_a, hotbin_a);
                    hotbin_a %= 17;
                    hotbin_a = (f64::from(hotbin_a) * (0.0635)) as i32;
                    if self.flip {
                        hotbin_a = -hotbin_a;
                    }
                    input_sample_l += f64::from(hotbin_a);
                    input_sample_r += f64::from(hotbin_a);
                    input_sample_l = f64::floor(input_sample_l);
                    input_sample_r = f64::floor(input_sample_r);
                }
                8 => {
                    abs_sample = f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[0] += abs_sample;
                    self.ns_l[0] /= 2.0;
                    abs_sample -= self.ns_l[0];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[1] += abs_sample;
                    self.ns_l[1] /= 2.0;
                    abs_sample -= self.ns_l[1];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[2] += abs_sample;
                    self.ns_l[2] /= 2.0;
                    abs_sample -= self.ns_l[2];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[3] += abs_sample;
                    self.ns_l[3] /= 2.0;
                    abs_sample -= self.ns_l[3];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[4] += abs_sample;
                    self.ns_l[4] /= 2.0;
                    abs_sample -= self.ns_l[4];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[5] += abs_sample;
                    self.ns_l[5] /= 2.0;
                    abs_sample -= self.ns_l[5];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[6] += abs_sample;
                    self.ns_l[6] /= 2.0;
                    abs_sample -= self.ns_l[6];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[7] += abs_sample;
                    self.ns_l[7] /= 2.0;
                    abs_sample -= self.ns_l[7];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[8] += abs_sample;
                    self.ns_l[8] /= 2.0;
                    abs_sample -= self.ns_l[8];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[9] += abs_sample;
                    self.ns_l[9] /= 2.0;
                    abs_sample -= self.ns_l[9];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[10] += abs_sample;
                    self.ns_l[10] /= 2.0;
                    abs_sample -= self.ns_l[10];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[11] += abs_sample;
                    self.ns_l[11] /= 2.0;
                    abs_sample -= self.ns_l[11];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[12] += abs_sample;
                    self.ns_l[12] /= 2.0;
                    abs_sample -= self.ns_l[12];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[13] += abs_sample;
                    self.ns_l[13] /= 2.0;
                    abs_sample -= self.ns_l[13];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.ns_l[14] += abs_sample;
                    self.ns_l[14] /= 2.0;
                    abs_sample -= self.ns_l[14];
                    abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
                    self.ns_l[15] += abs_sample;
                    self.ns_l[15] /= 2.0;
                    abs_sample -= self.ns_l[15];
                    abs_sample += input_sample_l;
                    if self.ns_odd_l > 0.0 {
                        self.ns_odd_l -= 0.97;
                    }
                    if self.ns_odd_l < 0.0 {
                        self.ns_odd_l += 0.97;
                    }
                    self.ns_odd_l -= self.ns_odd_l * self.ns_odd_l * self.ns_odd_l * 0.475;
                    self.ns_odd_l += self.prev_l;
                    abs_sample += self.ns_odd_l * 0.475;
                    self.prev_l = f64::floor(abs_sample) - input_sample_l;
                    input_sample_l = f64::floor(abs_sample);
                    abs_sample = f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[0] += abs_sample;
                    self.ns_r[0] /= 2.0;
                    abs_sample -= self.ns_r[0];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[1] += abs_sample;
                    self.ns_r[1] /= 2.0;
                    abs_sample -= self.ns_r[1];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[2] += abs_sample;
                    self.ns_r[2] /= 2.0;
                    abs_sample -= self.ns_r[2];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[3] += abs_sample;
                    self.ns_r[3] /= 2.0;
                    abs_sample -= self.ns_r[3];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[4] += abs_sample;
                    self.ns_r[4] /= 2.0;
                    abs_sample -= self.ns_r[4];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[5] += abs_sample;
                    self.ns_r[5] /= 2.0;
                    abs_sample -= self.ns_r[5];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[6] += abs_sample;
                    self.ns_r[6] /= 2.0;
                    abs_sample -= self.ns_r[6];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[7] += abs_sample;
                    self.ns_r[7] /= 2.0;
                    abs_sample -= self.ns_r[7];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[8] += abs_sample;
                    self.ns_r[8] /= 2.0;
                    abs_sample -= self.ns_r[8];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[9] += abs_sample;
                    self.ns_r[9] /= 2.0;
                    abs_sample -= self.ns_r[9];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[10] += abs_sample;
                    self.ns_r[10] /= 2.0;
                    abs_sample -= self.ns_r[10];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[11] += abs_sample;
                    self.ns_r[11] /= 2.0;
                    abs_sample -= self.ns_r[11];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[12] += abs_sample;
                    self.ns_r[12] /= 2.0;
                    abs_sample -= self.ns_r[12];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[13] += abs_sample;
                    self.ns_r[13] /= 2.0;
                    abs_sample -= self.ns_r[13];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.ns_r[14] += abs_sample;
                    self.ns_r[14] /= 2.0;
                    abs_sample -= self.ns_r[14];
                    abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
                    self.ns_r[15] += abs_sample;
                    self.ns_r[15] /= 2.0;
                    abs_sample -= self.ns_r[15];
                    abs_sample += input_sample_r;
                    if self.ns_odd_r > 0.0 {
                        self.ns_odd_r -= 0.97;
                    }
                    if self.ns_odd_r < 0.0 {
                        self.ns_odd_r += 0.97;
                    }
                    self.ns_odd_r -= self.ns_odd_r * self.ns_odd_r * self.ns_odd_r * 0.475;
                    self.ns_odd_r += self.prev_r;
                    abs_sample += self.ns_odd_r * 0.475;
                    self.prev_r = f64::floor(abs_sample) - input_sample_r;
                    input_sample_r = f64::floor(abs_sample);
                }
                9 => {
                    if input_sample_l > 0.0 {
                        input_sample_l += 0.383;
                    }
                    if input_sample_l < 0.0 {
                        input_sample_l -= 0.383;
                    }
                    if input_sample_r > 0.0 {
                        input_sample_r += 0.383;
                    }
                    if input_sample_r < 0.0 {
                        input_sample_r -= 0.383;
                    }
                    contingent_rnd = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.left);
                    contingent_rnd += f64::from(self.noise.left) / crate::noise::UINT_MAX - 1.0;
                    contingent_rnd *= randy_constant;
                    contingent_rnd -= self.contingent_err_l * omega_constant;
                    abs_sample = f64::abs(input_sample_l);
                    self.contingent_err_l = abs_sample - f64::floor(abs_sample);
                    contingent = self.contingent_err_l * 2.0;
                    if contingent > 1.0 {
                        contingent = (-contingent + 2.0) * omega_constant + exp_constant;
                    } else {
                        contingent = contingent * omega_constant + exp_constant;
                    }
                    if self.flip {
                        contingent_rnd = contingent_rnd * (1.0 - contingent) + contingent + 0.5;
                    } else {
                        contingent_rnd = contingent_rnd * (1.0 - contingent) - contingent + 0.5;
                    }
                    input_sample_l += contingent_rnd * contingent;
                    input_sample_l = f64::floor(input_sample_l);
                    contingent_rnd = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.right);
                    contingent_rnd += f64::from(self.noise.right) / crate::noise::UINT_MAX - 1.0;
                    contingent_rnd *= randy_constant;
                    contingent_rnd -= self.contingent_err_r * omega_constant;
                    abs_sample = f64::abs(input_sample_r);
                    self.contingent_err_r = abs_sample - f64::floor(abs_sample);
                    contingent = self.contingent_err_r * 2.0;
                    if contingent > 1.0 {
                        contingent = (-contingent + 2.0) * omega_constant + exp_constant;
                    } else {
                        contingent = contingent * omega_constant + exp_constant;
                    }
                    if self.flip {
                        contingent_rnd = contingent_rnd * (1.0 - contingent) + contingent + 0.5;
                    } else {
                        contingent_rnd = contingent_rnd * (1.0 - contingent) - contingent + 0.5;
                    }
                    input_sample_r += contingent_rnd * contingent;
                    input_sample_r = f64::floor(input_sample_r);
                }
                10 => {
                    if input_sample_l > 0.0 {
                        input_sample_l += 0.3333333333;
                    }
                    if input_sample_l < 0.0 {
                        input_sample_l -= 0.3333333333;
                    }
                    input_sample_l +=
                        f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.6666666666;
                    if input_sample_r > 0.0 {
                        input_sample_r += 0.3333333333;
                    }
                    if input_sample_r < 0.0 {
                        input_sample_r -= 0.3333333333;
                    }
                    input_sample_r +=
                        f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.6666666666;
                    benfordize = f64::floor(input_sample_l);
                    while benfordize.is_finite() && benfordize >= 1.0 {
                        benfordize /= 10.0;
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
                    hotbin_b = f64::floor(benfordize) as i32;
                    total_b = 0.0;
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
                }
                11 => {
                    benfordize = f64::floor(input_sample_l);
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
                    hotbin_b = f64::floor(benfordize) as i32;
                    total_b = 0.0;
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
                }
                12 => {
                    output_sample_l = (input_sample_l - self.last_sample_l) * trim;
                    output_sample_r = (input_sample_r - self.last_sample_r) * trim;
                    self.last_sample_l = input_sample_l;
                    self.last_sample_r = input_sample_r;
                    if output_sample_l > 1.0 {
                        output_sample_l = 1.0;
                    }
                    if output_sample_r > 1.0 {
                        output_sample_r = 1.0;
                    }
                    if output_sample_l < -1.0 {
                        output_sample_l = -1.0;
                    }
                    if output_sample_r < -1.0 {
                        output_sample_r = -1.0;
                    }
                    input_sample_l = output_sample_l;
                    input_sample_r = output_sample_r;
                }
                13 => {
                    gain = gaintarget;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    self.iir_sample_al =
                        self.iir_sample_al * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_al;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_bl =
                        self.iir_sample_bl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_bl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_cl =
                        self.iir_sample_cl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_cl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_dl =
                        self.iir_sample_dl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_dl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_el =
                        self.iir_sample_el * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_el;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_fl =
                        self.iir_sample_fl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_fl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_gl =
                        self.iir_sample_gl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_gl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_hl =
                        self.iir_sample_hl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_hl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_il =
                        self.iir_sample_il * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_il;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_jl =
                        self.iir_sample_jl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_jl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_kl =
                        self.iir_sample_kl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_kl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ll =
                        self.iir_sample_ll * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ll;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ml =
                        self.iir_sample_ml * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ml;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_nl =
                        self.iir_sample_nl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_nl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ol =
                        self.iir_sample_ol * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ol;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_pl =
                        self.iir_sample_pl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_pl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ql =
                        self.iir_sample_ql * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ql;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_rl =
                        self.iir_sample_rl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_rl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_sl =
                        self.iir_sample_sl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_sl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_tl =
                        self.iir_sample_tl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_tl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_ul =
                        self.iir_sample_ul * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ul;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_vl =
                        self.iir_sample_vl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_vl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_wl =
                        self.iir_sample_wl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_wl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_xl =
                        self.iir_sample_xl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_xl;
                    input_sample_l *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_yl =
                        self.iir_sample_yl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_yl;
                    input_sample_l *= gain;

                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    self.iir_sample_zl =
                        self.iir_sample_zl * alt_amount + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_zl;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    gain = gaintarget;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    self.iir_sample_ar =
                        self.iir_sample_ar * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ar;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_br =
                        self.iir_sample_br * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_br;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_cr =
                        self.iir_sample_cr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_cr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_dr =
                        self.iir_sample_dr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_dr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_er =
                        self.iir_sample_er * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_er;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_fr =
                        self.iir_sample_fr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_fr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_gr =
                        self.iir_sample_gr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_gr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_hr =
                        self.iir_sample_hr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_hr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ir =
                        self.iir_sample_ir * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ir;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_jr =
                        self.iir_sample_jr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_jr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_kr =
                        self.iir_sample_kr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_kr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_lr =
                        self.iir_sample_lr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_lr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_mr =
                        self.iir_sample_mr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_mr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_nr =
                        self.iir_sample_nr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_nr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_or =
                        self.iir_sample_or * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_or;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_pr =
                        self.iir_sample_pr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_pr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_qr =
                        self.iir_sample_qr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_qr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_rr =
                        self.iir_sample_rr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_rr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_sr =
                        self.iir_sample_sr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_sr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_tr =
                        self.iir_sample_tr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_tr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ur =
                        self.iir_sample_ur * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ur;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_vr =
                        self.iir_sample_vr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_vr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_wr =
                        self.iir_sample_wr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_wr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_xr =
                        self.iir_sample_xr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_xr;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_yr =
                        self.iir_sample_yr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_yr;
                    input_sample_r *= gain;

                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_zr =
                        self.iir_sample_zr * alt_amount + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_zr;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                }
                14 => {
                    bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                    if input_sample_l > 0.0 {
                        input_sample_l = bridgerectifier;
                    } else {
                        input_sample_l = -bridgerectifier;
                    }
                    silhouette = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.left);
                    silhouette -= 0.5;
                    silhouette *= 2.0;
                    silhouette *= f64::abs(input_sample_l);
                    smoother = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    smoother -= 0.5;
                    smoother *= 2.0;
                    smoother *= f64::abs(self.last_sample_l);
                    self.last_sample_l = input_sample_l;
                    silhouette += smoother;
                    bridgerectifier = f64::abs(silhouette) * 1.57079633;
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    bridgerectifier = f64::sin(bridgerectifier);
                    if silhouette > 0.0 {
                        silhouette = bridgerectifier;
                    } else {
                        silhouette = -bridgerectifier;
                    }
                    input_sample_l = (silhouette + self.out_sample_l) / 2.0;
                    self.out_sample_l = silhouette;
                    bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                    if input_sample_r > 0.0 {
                        input_sample_r = bridgerectifier;
                    } else {
                        input_sample_r = -bridgerectifier;
                    }
                    silhouette = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.right);
                    silhouette -= 0.5;
                    silhouette *= 2.0;
                    silhouette *= f64::abs(input_sample_r);
                    smoother = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    smoother -= 0.5;
                    smoother *= 2.0;
                    smoother *= f64::abs(self.last_sample_r);
                    self.last_sample_r = input_sample_r;
                    silhouette += smoother;
                    bridgerectifier = f64::abs(silhouette) * 1.57079633;
                    if bridgerectifier > 1.57079633 {
                        bridgerectifier = 1.57079633;
                    }
                    bridgerectifier = f64::sin(bridgerectifier);
                    if silhouette > 0.0 {
                        silhouette = bridgerectifier;
                    } else {
                        silhouette = -bridgerectifier;
                    }
                    input_sample_r = (silhouette + self.out_sample_r) / 2.0;
                    self.out_sample_r = silhouette;
                }
                _ => {}
            }
            self.flip = !self.flip;
            if high_res {
                input_sample_l /= 256.0;
                input_sample_r /= 256.0;
            }
            if dithering {
                input_sample_l /= 32768.0;
                input_sample_r /= 32768.0;
            }
            if dtype == 8 {
                self.noise_shaping_l += input_sample_l - f64::from(dry_sample_l);
                self.noise_shaping_r += input_sample_r - f64::from(dry_sample_r);
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
