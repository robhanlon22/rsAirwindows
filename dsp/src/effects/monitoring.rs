//! Monitoring · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&[
    "Out24", "Out16", "Peaks", "Slew", "Subs", "Mono", "Side", "Vinyl", "Aurat", "MonoRat",
    "MonoLat", "Phone", "Cans A", "Cans B", "Cans C", "Cans D", "V Trick",
]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Monitoring",
    "rsmoni",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);

#[derive(Debug)]
struct State {
    byn_l: [f64; 13],
    byn_r: [f64; 13],
    noise_shaping_l: f64,
    noise_shaping_r: f64,
    a_l: Box<[f64]>,
    b_l: Box<[f64]>,
    c_l: Box<[f64]>,
    d_l: Box<[f64]>,
    a_r: Box<[f64]>,
    b_r: Box<[f64]>,
    c_r: Box<[f64]>,
    d_r: Box<[f64]>,
    ax: i32,
    bx: i32,
    cx: i32,
    dx: i32,
    last_sample_l: f64,
    last_sample_r: f64,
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
    biquad_l: [f64; 11],
    biquad_r: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            byn_l: [0.0; 13],
            byn_r: [0.0; 13],
            noise_shaping_l: 0.0,
            noise_shaping_r: 0.0,
            a_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_l), 0.0, 1503),
            b_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_l), 0.0, 1503),
            c_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.c_l), 0.0, 1503),
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 1503),
            a_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_r), 0.0, 1503),
            b_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_r), 0.0, 1503),
            c_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.c_r), 0.0, 1503),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 1503),
            ax: 1,
            bx: 1,
            cx: 1,
            dx: 1,
            last_sample_l: 0.0,
            last_sample_r: 0.0,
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
            biquad_l: [0.0; 11],
            biquad_r: [0.0; 11],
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

impl Kernel<1> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_monitor] = params;
        let overallscale = crate::math::scale(sample_rate);
        let processing = MODES.index(control_monitor) as i32;
        let am: i32 = (149.0 * overallscale) as i32;
        let bm: i32 = (179.0 * overallscale) as i32;
        let cm: i32 = (191.0 * overallscale) as i32;
        let dm: i32 = (223.0 * overallscale) as i32;
        let mut allpasstemp: i32;
        self.biquad_l[0] = 0.0375 / overallscale;
        self.biquad_l[1] = 0.1575;
        if processing == 7 {
            self.biquad_l[0] = 0.0385 / overallscale;
            self.biquad_l[1] = 0.0825;
        }
        if processing == 11 {
            self.biquad_l[0] = 0.1245 / overallscale;
            self.biquad_l[1] = 0.46;
        }
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_l[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_l[1] + k * k);
        self.biquad_l[2] = k / self.biquad_l[1] * norm;
        self.biquad_l[4] = -self.biquad_l[2];
        self.biquad_l[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_l[6] = (1.0 - k / self.biquad_l[1] + k * k) * norm;
        self.biquad_r[0] = 0.0375 / overallscale;
        self.biquad_r[1] = 0.1575;
        if processing == 7 {
            self.biquad_r[0] = 0.0385 / overallscale;
            self.biquad_r[1] = 0.0825;
        }
        if processing == 11 {
            self.biquad_r[0] = 0.1245 / overallscale;
            self.biquad_r[1] = 0.46;
        }
        k = f64::tan(std::f64::consts::PI * self.biquad_r[0]);
        norm = 1.0 / (1.0 + k / self.biquad_r[1] + k * k);
        self.biquad_r[2] = k / self.biquad_r[1] * norm;
        self.biquad_r[4] = -self.biquad_r[2];
        self.biquad_r[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_r[6] = (1.0 - k / self.biquad_r[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            match processing {
                0 | 1 => {}
                2 => {
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r = f64::asin(input_sample_r);
                    allpasstemp = self.ax - 1;
                    if allpasstemp < 0 || allpasstemp > am {
                        allpasstemp = am;
                    }
                    input_sample_l -= self.a_l[allpasstemp as usize] * 0.5;
                    self.a_l[self.ax as usize] = input_sample_l;
                    input_sample_l *= 0.5;
                    input_sample_r -= self.a_r[allpasstemp as usize] * 0.5;
                    self.a_r[self.ax as usize] = input_sample_r;
                    input_sample_r *= 0.5;
                    self.ax -= 1;
                    if self.ax < 0 || self.ax > am {
                        self.ax = am;
                    }
                    input_sample_l += self.a_l[self.ax as usize];
                    input_sample_r += self.a_r[self.ax as usize];
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r = f64::asin(input_sample_r);
                    allpasstemp = self.bx - 1;
                    if allpasstemp < 0 || allpasstemp > bm {
                        allpasstemp = bm;
                    }
                    input_sample_l -= self.b_l[allpasstemp as usize] * 0.5;
                    self.b_l[self.bx as usize] = input_sample_l;
                    input_sample_l *= 0.5;
                    input_sample_r -= self.b_r[allpasstemp as usize] * 0.5;
                    self.b_r[self.bx as usize] = input_sample_r;
                    input_sample_r *= 0.5;
                    self.bx -= 1;
                    if self.bx < 0 || self.bx > bm {
                        self.bx = bm;
                    }
                    input_sample_l += self.b_l[self.bx as usize];
                    input_sample_r += self.b_r[self.bx as usize];
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r = f64::asin(input_sample_r);
                    allpasstemp = self.cx - 1;
                    if allpasstemp < 0 || allpasstemp > cm {
                        allpasstemp = cm;
                    }
                    input_sample_l -= self.c_l[allpasstemp as usize] * 0.5;
                    self.c_l[self.cx as usize] = input_sample_l;
                    input_sample_l *= 0.5;
                    input_sample_r -= self.c_r[allpasstemp as usize] * 0.5;
                    self.c_r[self.cx as usize] = input_sample_r;
                    input_sample_r *= 0.5;
                    self.cx -= 1;
                    if self.cx < 0 || self.cx > cm {
                        self.cx = cm;
                    }
                    input_sample_l += self.c_l[self.cx as usize];
                    input_sample_r += self.c_r[self.cx as usize];
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r = f64::asin(input_sample_r);
                    allpasstemp = self.dx - 1;
                    if allpasstemp < 0 || allpasstemp > dm {
                        allpasstemp = dm;
                    }
                    input_sample_l -= self.d_l[allpasstemp as usize] * 0.5;
                    self.d_l[self.dx as usize] = input_sample_l;
                    input_sample_l *= 0.5;
                    input_sample_r -= self.d_r[allpasstemp as usize] * 0.5;
                    self.d_r[self.dx as usize] = input_sample_r;
                    input_sample_r *= 0.5;
                    self.dx -= 1;
                    if self.dx < 0 || self.dx > dm {
                        self.dx = dm;
                    }
                    input_sample_l += self.d_l[self.dx as usize];
                    input_sample_r += self.d_r[self.dx as usize];
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r = f64::asin(input_sample_r);
                    input_sample_l *= 0.63679;
                    input_sample_r *= 0.63679;
                }
                3 => {
                    let trim: f64 = 2.302585092994046;
                    let mut slew_sample: f64 = (input_sample_l - self.last_sample_l) * trim;
                    self.last_sample_l = input_sample_l;
                    slew_sample = slew_sample.clamp(-1.0, 1.0);
                    input_sample_l = slew_sample;
                    slew_sample = (input_sample_r - self.last_sample_r) * trim;
                    self.last_sample_r = input_sample_r;
                    slew_sample = slew_sample.clamp(-1.0, 1.0);
                    input_sample_r = slew_sample;
                }
                4 => {
                    let iir_amount: f64 = 2250.0 / 44100.0 / overallscale;
                    let mut gain: f64 = 1.42;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    self.iir_sample_al =
                        self.iir_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_al;
                    self.iir_sample_ar =
                        self.iir_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ar;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_bl =
                        self.iir_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_bl;
                    self.iir_sample_br =
                        self.iir_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_br;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_cl =
                        self.iir_sample_cl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_cl;
                    self.iir_sample_cr =
                        self.iir_sample_cr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_cr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_dl =
                        self.iir_sample_dl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_dl;
                    self.iir_sample_dr =
                        self.iir_sample_dr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_dr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_el =
                        self.iir_sample_el * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_el;
                    self.iir_sample_er =
                        self.iir_sample_er * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_er;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_fl =
                        self.iir_sample_fl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_fl;
                    self.iir_sample_fr =
                        self.iir_sample_fr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_fr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_gl =
                        self.iir_sample_gl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_gl;
                    self.iir_sample_gr =
                        self.iir_sample_gr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_gr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_hl =
                        self.iir_sample_hl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_hl;
                    self.iir_sample_hr =
                        self.iir_sample_hr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_hr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_il =
                        self.iir_sample_il * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_il;
                    self.iir_sample_ir =
                        self.iir_sample_ir * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ir;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_jl =
                        self.iir_sample_jl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_jl;
                    self.iir_sample_jr =
                        self.iir_sample_jr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_jr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_kl =
                        self.iir_sample_kl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_kl;
                    self.iir_sample_kr =
                        self.iir_sample_kr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_kr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ll =
                        self.iir_sample_ll * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ll;
                    self.iir_sample_lr =
                        self.iir_sample_lr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_lr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ml =
                        self.iir_sample_ml * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ml;
                    self.iir_sample_mr =
                        self.iir_sample_mr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_mr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_nl =
                        self.iir_sample_nl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_nl;
                    self.iir_sample_nr =
                        self.iir_sample_nr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_nr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ol =
                        self.iir_sample_ol * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ol;
                    self.iir_sample_or =
                        self.iir_sample_or * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_or;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_pl =
                        self.iir_sample_pl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_pl;
                    self.iir_sample_pr =
                        self.iir_sample_pr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_pr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ql =
                        self.iir_sample_ql * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ql;
                    self.iir_sample_qr =
                        self.iir_sample_qr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_qr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_rl =
                        self.iir_sample_rl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_rl;
                    self.iir_sample_rr =
                        self.iir_sample_rr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_rr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_sl =
                        self.iir_sample_sl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_sl;
                    self.iir_sample_sr =
                        self.iir_sample_sr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_sr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_tl =
                        self.iir_sample_tl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_tl;
                    self.iir_sample_tr =
                        self.iir_sample_tr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_tr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_ul =
                        self.iir_sample_ul * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_ul;
                    self.iir_sample_ur =
                        self.iir_sample_ur * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_ur;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_vl =
                        self.iir_sample_vl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_vl;
                    self.iir_sample_vr =
                        self.iir_sample_vr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_vr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_wl =
                        self.iir_sample_wl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_wl;
                    self.iir_sample_wr =
                        self.iir_sample_wr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_wr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_xl =
                        self.iir_sample_xl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_xl;
                    self.iir_sample_xr =
                        self.iir_sample_xr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_xr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;
                    gain = (gain - 1.0) * 0.75 + 1.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_yl =
                        self.iir_sample_yl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_yl;
                    self.iir_sample_yr =
                        self.iir_sample_yr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_yr;
                    input_sample_l *= gain;
                    input_sample_r *= gain;

                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    self.iir_sample_zl =
                        self.iir_sample_zl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                    input_sample_l = self.iir_sample_zl;
                    self.iir_sample_zr =
                        self.iir_sample_zr * (1.0 - iir_amount) + input_sample_r * iir_amount;
                    input_sample_r = self.iir_sample_zr;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                }
                5 | 6 => {
                    let mut mid = input_sample_l + input_sample_r;
                    let mut side = input_sample_l - input_sample_r;
                    if processing < 6 {
                        side = 0.0;
                    } else {
                        mid = 0.0;
                    }
                    input_sample_l = (mid + side) / 2.0;
                    input_sample_r = (mid - side) / 2.0;
                }
                7..=11 => {
                    if processing == 9 {
                        input_sample_r = (input_sample_l + input_sample_r) * 0.5;
                        input_sample_l = 0.0;
                    }
                    if processing == 10 {
                        input_sample_l = (input_sample_l + input_sample_r) * 0.5;
                        input_sample_r = 0.0;
                    }
                    if processing == 11 {
                        let m: f64 = (input_sample_l + input_sample_r) * 0.5;
                        input_sample_l = m;
                        input_sample_r = m;
                    }
                    input_sample_l = f64::sin(input_sample_l);
                    input_sample_r = f64::sin(input_sample_r);
                    let temp_sample_l: f64 = input_sample_l * self.biquad_l[2] + self.biquad_l[7];
                    self.biquad_l[7] = -temp_sample_l * self.biquad_l[5] + self.biquad_l[8];
                    self.biquad_l[8] =
                        input_sample_l * self.biquad_l[4] - temp_sample_l * self.biquad_l[6];
                    input_sample_l = temp_sample_l;
                    let temp_sample_r: f64 = input_sample_r * self.biquad_r[2] + self.biquad_r[7];
                    self.biquad_r[7] = -temp_sample_r * self.biquad_r[5] + self.biquad_r[8];
                    self.biquad_r[8] =
                        input_sample_r * self.biquad_r[4] - temp_sample_r * self.biquad_r[6];
                    input_sample_r = temp_sample_r;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l);
                    input_sample_r = f64::asin(input_sample_r);
                }
                12..=15 => {
                    if processing == 12 {
                        input_sample_l *= 0.855;
                        input_sample_r *= 0.855;
                    }
                    if processing == 13 {
                        input_sample_l *= 0.748;
                        input_sample_r *= 0.748;
                    }
                    if processing == 14 {
                        input_sample_l *= 0.713;
                        input_sample_r *= 0.713;
                    }
                    if processing == 15 {
                        input_sample_l *= 0.68;
                        input_sample_r *= 0.68;
                    }
                    input_sample_l = f64::sin(input_sample_l);
                    input_sample_r = f64::sin(input_sample_r);
                    let mut dry_sample_l: f64 = input_sample_l;
                    let mut dry_sample_r: f64 = input_sample_r;
                    let bass: f64 =
                        f64::from(i32::wrapping_mul(processing, processing)) * 1e-05 / overallscale;
                    let mid = input_sample_l + input_sample_r;
                    let mut side = input_sample_l - input_sample_r;
                    self.iir_sample_al =
                        self.iir_sample_al * (1.0 - bass * 0.618) + side * bass * 0.618;
                    side -= self.iir_sample_al;
                    input_sample_l = (mid + side) / 2.0;
                    input_sample_r = (mid - side) / 2.0;
                    allpasstemp = self.ax - 1;
                    if allpasstemp < 0 || allpasstemp > am {
                        allpasstemp = am;
                    }
                    input_sample_l -= self.a_l[allpasstemp as usize] * 0.5;
                    self.a_l[self.ax as usize] = input_sample_l;
                    input_sample_l *= 0.5;
                    input_sample_r -= self.a_r[allpasstemp as usize] * 0.5;
                    self.a_r[self.ax as usize] = input_sample_r;
                    input_sample_r *= 0.5;
                    self.ax -= 1;
                    if self.ax < 0 || self.ax > am {
                        self.ax = am;
                    }
                    input_sample_l += self.a_l[self.ax as usize] * 0.5;
                    input_sample_r += self.a_r[self.ax as usize] * 0.5;
                    if self.ax == am {
                        input_sample_l += self.a_l[0] * 0.5;
                        input_sample_r += self.a_r[0] * 0.5;
                    } else {
                        input_sample_l += self.a_l[(self.ax + 1) as usize] * 0.5;
                        input_sample_r += self.a_r[(self.ax + 1) as usize] * 0.5;
                    }
                    if processing == 12 {
                        input_sample_l *= 0.125;
                        input_sample_r *= 0.125;
                    }
                    if processing == 13 {
                        input_sample_l *= 0.25;
                        input_sample_r *= 0.25;
                    }
                    if processing == 14 {
                        input_sample_l *= 0.3;
                        input_sample_r *= 0.3;
                    }
                    if processing == 15 {
                        input_sample_l *= 0.35;
                        input_sample_r *= 0.35;
                    }
                    dry_sample_l += input_sample_r;
                    dry_sample_r += input_sample_l;
                    allpasstemp = self.dx - 1;
                    if allpasstemp < 0 || allpasstemp > dm {
                        allpasstemp = dm;
                    }
                    input_sample_l -= self.d_l[allpasstemp as usize] * 0.5;
                    self.d_l[self.dx as usize] = input_sample_l;
                    input_sample_l *= 0.5;
                    input_sample_r -= self.d_r[allpasstemp as usize] * 0.5;
                    self.d_r[self.dx as usize] = input_sample_r;
                    input_sample_r *= 0.5;
                    self.dx -= 1;
                    if self.dx < 0 || self.dx > dm {
                        self.dx = dm;
                    }
                    input_sample_l += self.d_l[self.dx as usize] * 0.5;
                    input_sample_r += self.d_r[self.dx as usize] * 0.5;
                    if self.dx == dm {
                        input_sample_l += self.d_l[0] * 0.5;
                        input_sample_r += self.d_r[0] * 0.5;
                    } else {
                        input_sample_l += self.d_l[(self.dx + 1) as usize] * 0.5;
                        input_sample_r += self.d_r[(self.dx + 1) as usize] * 0.5;
                    }
                    input_sample_l *= 0.25;
                    input_sample_r *= 0.25;
                    dry_sample_l += input_sample_r;
                    dry_sample_r += input_sample_l;
                    input_sample_l = dry_sample_l;
                    input_sample_r = dry_sample_r;
                    let mid = input_sample_l + input_sample_r;
                    let mut side = input_sample_l - input_sample_r;
                    self.iir_sample_ar = self.iir_sample_ar * (1.0 - bass) + side * bass;
                    side -= self.iir_sample_ar;
                    input_sample_l = (mid + side) / 2.0;
                    input_sample_r = (mid - side) / 2.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    input_sample_l = f64::asin(input_sample_l);
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                    input_sample_r = f64::asin(input_sample_r);
                }
                16 => {
                    let input_sample: f64 = (input_sample_l + input_sample_r) * 0.5;
                    input_sample_l = -input_sample;
                    input_sample_r = input_sample;
                }
                _ => {}
            }
            if processing == 1 {
                input_sample_l *= 32768.0;
                input_sample_r *= 32768.0;
            } else {
                input_sample_l *= 8388608.0;
                input_sample_r *= 8388608.0;
            }
            let mut cutbins_l: bool;
            cutbins_l = false;
            let mut cutbins_r: bool;
            cutbins_r = false;
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l -= self.noise_shaping_l;
            input_sample_r -= self.noise_shaping_r;
            let mut benfordize = f64::floor(input_sample_l);
            while benfordize.is_finite() && benfordize >= 1.0 {
                benfordize /= 10.0;
            }
            while benfordize < 1.0 && benfordize > 1e-07 {
                benfordize *= 10.0;
            }
            let mut hotbin_a: i32;
            hotbin_a = f64::floor(benfordize) as i32;
            let mut total_a: f64 = 0.0;
            if hotbin_a > 0 && hotbin_a < 10 {
                self.byn_l[hotbin_a as usize] += 1.0;
                if self.byn_l[hotbin_a as usize] > 982.0 {
                    cutbins_l = true;
                }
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
            while benfordize < 1.0 && benfordize > 1e-07 {
                benfordize *= 10.0;
            }
            let mut hotbin_b: i32;
            hotbin_b = f64::floor(benfordize) as i32;
            let mut total_b: f64 = 0.0;
            if hotbin_b > 0 && hotbin_b < 10 {
                self.byn_l[hotbin_b as usize] += 1.0;
                if self.byn_l[hotbin_b as usize] > 982.0 {
                    cutbins_l = true;
                }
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
            let mut output_sample: f64;
            if total_a < total_b {
                self.byn_l[hotbin_a as usize] += 1.0;
                output_sample = f64::floor(input_sample_l);
            } else {
                self.byn_l[hotbin_b as usize] += 1.0;
                output_sample = f64::floor(input_sample_l + 1.0);
            }
            if cutbins_l {
                self.byn_l[1] *= 0.99;
                self.byn_l[2] *= 0.99;
                self.byn_l[3] *= 0.99;
                self.byn_l[4] *= 0.99;
                self.byn_l[5] *= 0.99;
                self.byn_l[6] *= 0.99;
                self.byn_l[7] *= 0.99;
                self.byn_l[8] *= 0.99;
                self.byn_l[9] *= 0.99;
                self.byn_l[10] *= 0.99;
            }
            self.noise_shaping_l += output_sample - dry_sample_l;
            if self.noise_shaping_l > f64::abs(input_sample_l) {
                self.noise_shaping_l = f64::abs(input_sample_l);
            }
            if self.noise_shaping_l < -f64::abs(input_sample_l) {
                self.noise_shaping_l = -f64::abs(input_sample_l);
            }
            if processing == 1 {
                input_sample_l = output_sample / 32768.0;
            } else {
                input_sample_l = output_sample / 8388608.0;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            benfordize = f64::floor(input_sample_r);
            while benfordize.is_finite() && benfordize >= 1.0 {
                benfordize /= 10.0;
            }
            while benfordize < 1.0 && benfordize > 1e-07 {
                benfordize *= 10.0;
            }
            hotbin_a = f64::floor(benfordize) as i32;
            total_a = 0.0;
            if hotbin_a > 0 && hotbin_a < 10 {
                self.byn_r[hotbin_a as usize] += 1.0;
                if self.byn_r[hotbin_a as usize] > 982.0 {
                    cutbins_r = true;
                }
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
            while benfordize < 1.0 && benfordize > 1e-07 {
                benfordize *= 10.0;
            }
            hotbin_b = f64::floor(benfordize) as i32;
            total_b = 0.0;
            if hotbin_b > 0 && hotbin_b < 10 {
                self.byn_r[hotbin_b as usize] += 1.0;
                if self.byn_r[hotbin_b as usize] > 982.0 {
                    cutbins_r = true;
                }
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
                output_sample = f64::floor(input_sample_r);
            } else {
                self.byn_r[hotbin_b as usize] += 1.0;
                output_sample = f64::floor(input_sample_r + 1.0);
            }
            if cutbins_r {
                self.byn_r[1] *= 0.99;
                self.byn_r[2] *= 0.99;
                self.byn_r[3] *= 0.99;
                self.byn_r[4] *= 0.99;
                self.byn_r[5] *= 0.99;
                self.byn_r[6] *= 0.99;
                self.byn_r[7] *= 0.99;
                self.byn_r[8] *= 0.99;
                self.byn_r[9] *= 0.99;
                self.byn_r[10] *= 0.99;
            }
            self.noise_shaping_r += output_sample - dry_sample_r;
            if self.noise_shaping_r > f64::abs(input_sample_r) {
                self.noise_shaping_r = f64::abs(input_sample_r);
            }
            if self.noise_shaping_r < -f64::abs(input_sample_r) {
                self.noise_shaping_r = -f64::abs(input_sample_r);
            }
            if processing == 1 {
                input_sample_r = output_sample / 32768.0;
            } else {
                input_sample_r = output_sample / 8388608.0;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
