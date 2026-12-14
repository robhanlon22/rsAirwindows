//! CStrip2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "CStrip2",
    "rscst2",
    &[
        Parameter::new("Treble", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("TrebFrq", 0.5)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("BassFrq", 0.5)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("LowCap", 1.0),
        Parameter::new("HiCap", 0.0),
        Parameter::new("Compres", 0.0),
        Parameter::new("CompSpd", 0.0),
        Parameter::new("Output", 0.33),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    last2_sample_l: f64,
    last_sample_r: f64,
    last2_sample_r: f64,
    iir_highpass_al: f64,
    iir_highpass_bl: f64,
    iir_highpass_cl: f64,
    iir_highpass_dl: f64,
    iir_highpass_el: f64,
    iir_highpass_fl: f64,
    iir_lowpass_al: f64,
    iir_lowpass_bl: f64,
    iir_lowpass_cl: f64,
    iir_lowpass_dl: f64,
    iir_lowpass_el: f64,
    iir_lowpass_fl: f64,
    iir_highpass_ar: f64,
    iir_highpass_br: f64,
    iir_highpass_cr: f64,
    iir_highpass_dr: f64,
    iir_highpass_er: f64,
    iir_highpass_fr: f64,
    iir_lowpass_ar: f64,
    iir_lowpass_br: f64,
    iir_lowpass_cr: f64,
    iir_lowpass_dr: f64,
    iir_lowpass_er: f64,
    iir_lowpass_fr: f64,
    count: i32,
    iir_high_sample_la: f64,
    iir_high_sample_lb: f64,
    iir_high_sample_lc: f64,
    iir_high_sample_ld: f64,
    iir_high_sample_le: f64,
    iir_low_sample_la: f64,
    iir_low_sample_lb: f64,
    iir_low_sample_lc: f64,
    iir_low_sample_ld: f64,
    iir_low_sample_le: f64,
    iir_high_sample_l: f64,
    iir_low_sample_l: f64,
    iir_high_sample_ra: f64,
    iir_high_sample_rb: f64,
    iir_high_sample_rc: f64,
    iir_high_sample_rd: f64,
    iir_high_sample_re: f64,
    iir_low_sample_ra: f64,
    iir_low_sample_rb: f64,
    iir_low_sample_rc: f64,
    iir_low_sample_rd: f64,
    iir_low_sample_re: f64,
    iir_high_sample_r: f64,
    iir_low_sample_r: f64,
    triplet_la: f64,
    triplet_lb: f64,
    triplet_lc: f64,
    triplet_factor_l: f64,
    triplet_ra: f64,
    triplet_rb: f64,
    triplet_rc: f64,
    triplet_factor_r: f64,
    flip: bool,
    flipthree: i32,
    control_apos_l: f64,
    control_aneg_l: f64,
    control_bpos_l: f64,
    control_bneg_l: f64,
    targetpos_l: f64,
    targetneg_l: f64,
    avg_la: f64,
    avg_lb: f64,
    nvg_la: f64,
    nvg_lb: f64,
    control_apos_r: f64,
    control_aneg_r: f64,
    control_bpos_r: f64,
    control_bneg_r: f64,
    targetpos_r: f64,
    targetneg_r: f64,
    avg_ra: f64,
    avg_rb: f64,
    nvg_ra: f64,
    nvg_rb: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            last_sample_l: 0.0,
            last2_sample_l: 0.0,
            last_sample_r: 0.0,
            last2_sample_r: 0.0,
            iir_highpass_al: 0.0,
            iir_highpass_bl: 0.0,
            iir_highpass_cl: 0.0,
            iir_highpass_dl: 0.0,
            iir_highpass_el: 0.0,
            iir_highpass_fl: 0.0,
            iir_lowpass_al: 0.0,
            iir_lowpass_bl: 0.0,
            iir_lowpass_cl: 0.0,
            iir_lowpass_dl: 0.0,
            iir_lowpass_el: 0.0,
            iir_lowpass_fl: 0.0,
            iir_highpass_ar: 0.0,
            iir_highpass_br: 0.0,
            iir_highpass_cr: 0.0,
            iir_highpass_dr: 0.0,
            iir_highpass_er: 0.0,
            iir_highpass_fr: 0.0,
            iir_lowpass_ar: 0.0,
            iir_lowpass_br: 0.0,
            iir_lowpass_cr: 0.0,
            iir_lowpass_dr: 0.0,
            iir_lowpass_er: 0.0,
            iir_lowpass_fr: 0.0,
            count: 0,
            iir_high_sample_la: 0.0,
            iir_high_sample_lb: 0.0,
            iir_high_sample_lc: 0.0,
            iir_high_sample_ld: 0.0,
            iir_high_sample_le: 0.0,
            iir_low_sample_la: 0.0,
            iir_low_sample_lb: 0.0,
            iir_low_sample_lc: 0.0,
            iir_low_sample_ld: 0.0,
            iir_low_sample_le: 0.0,
            iir_high_sample_l: 0.0,
            iir_low_sample_l: 0.0,
            iir_high_sample_ra: 0.0,
            iir_high_sample_rb: 0.0,
            iir_high_sample_rc: 0.0,
            iir_high_sample_rd: 0.0,
            iir_high_sample_re: 0.0,
            iir_low_sample_ra: 0.0,
            iir_low_sample_rb: 0.0,
            iir_low_sample_rc: 0.0,
            iir_low_sample_rd: 0.0,
            iir_low_sample_re: 0.0,
            iir_high_sample_r: 0.0,
            iir_low_sample_r: 0.0,
            triplet_la: 0.0,
            triplet_lb: 0.0,
            triplet_lc: 0.0,
            triplet_factor_l: 0.0,
            triplet_ra: 0.0,
            triplet_rb: 0.0,
            triplet_rc: 0.0,
            triplet_factor_r: 0.0,
            flip: false,
            flipthree: 0,
            control_apos_l: 1.0,
            control_aneg_l: 1.0,
            control_bpos_l: 1.0,
            control_bneg_l: 1.0,
            targetpos_l: 1.0,
            targetneg_l: 1.0,
            avg_la: 0.0,
            avg_lb: 0.0,
            nvg_la: 0.0,
            nvg_lb: 0.0,
            control_apos_r: 1.0,
            control_aneg_r: 1.0,
            control_bpos_r: 1.0,
            control_bneg_r: 1.0,
            targetpos_r: 1.0,
            targetneg_r: 1.0,
            avg_ra: 0.0,
            avg_rb: 0.0,
            nvg_ra: 0.0,
            nvg_rb: 0.0,
        };
        state.avg_la = state.avg_lb;
        state.nvg_lb = 0.0;
        state.nvg_la = state.nvg_lb;
        state.avg_rb = 0.0;
        state.avg_ra = state.avg_rb;
        state.nvg_rb = 0.0;
        state.nvg_ra = state.nvg_rb;
        state
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_treble, control_mid, control_bass, control_treb_frq, control_bass_frq, control_low_cap, control_hi_cap, control_compres, control_comp_spd, control_output] =
            params;
        let mut overallscale: f64 = 1.0;
        overallscale /= 44100.0;
        let mut compscale: f64 = overallscale;
        overallscale = sample_rate;
        compscale *= overallscale;
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let mut high_sample_l: f64 = 0.0;
        let mut mid_sample_l: f64;
        let mut bass_sample_l: f64 = 0.0;
        let mut high_sample_r: f64 = 0.0;
        let mut mid_sample_r: f64;
        let mut bass_sample_r: f64 = 0.0;
        let mut density_a = f64::from(control_treble) * 12.0 - 6.0;
        let mut density_b = f64::from(control_mid) * 12.0 - 6.0;
        let mut density_c = f64::from(control_bass) * 12.0 - 6.0;
        let mut engage_eq: bool = true;
        if 0.0 == density_a && 0.0 == density_b && 0.0 == density_c {
            engage_eq = false;
        }
        density_a = f64::powf(10.0, density_a / 20.0) - 1.0;
        density_b = f64::powf(10.0, density_b / 20.0) - 1.0;
        density_c = f64::powf(10.0, density_c / 20.0) - 1.0;
        let triplet_intensity: f64 = -density_a;
        let iir_amount_a: f64 =
            (f64::from(control_treb_frq * control_treb_frq) * 15.0 + 1.0) * 1000.0 / overallscale;
        let iir_amount_b: f64 =
            (f64::from(control_bass_frq * control_bass_frq) * 1570.0 + 30.0) * 10.0 / overallscale;
        let mut bridgerectifier: f64;
        let out_a = f64::abs(density_a);
        let out_b = f64::abs(density_b);
        let out_c = f64::abs(density_c);
        let lowpass_amount = f64::powf(f64::from(control_low_cap), 2.0);
        let highpass_amount = f64::powf(f64::from(control_hi_cap), 2.0);
        let mut engage_capacitor: bool = false;
        if lowpass_amount < 1.0 || highpass_amount > 0.0 {
            engage_capacitor = true;
        }
        let mut inputpos: f64;
        let mut inputneg: f64;
        let mut calcpos: f64;
        let mut calcneg: f64;
        let mut outputpos: f64;
        let mut outputneg: f64;
        let mut totalmultiplier: f64;
        let inputgain = f64::powf(f64::from(control_compres), 4.0) * 35.0 + 1.0;
        let mut compoutgain: f64 = inputgain;
        compoutgain -= 1.0;
        compoutgain /= 1.2;
        compoutgain += 1.0;
        let mut divisor: f64 = 0.008 * f64::powf(f64::from(control_comp_spd), 2.0) + 0.0004;
        divisor /= compscale;
        let remainder: f64 = divisor;
        divisor = 1.0 - divisor;
        let mut engage_comp: bool = false;
        if inputgain > 1.0 {
            engage_comp = true;
        }
        let outputgain = f64::from(control_output) * 3.0;
        let mut density: f64 = outputgain - 1.0;
        if density < 0.0 {
            density = 0.0;
        }
        let mut phattity: f64 = density - 1.0;
        if density > 1.0 {
            density = 1.0;
        }
        if phattity < 0.0 {
            phattity = 0.0;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if engage_capacitor {
                self.count += 1;
                if self.count > 5 {
                    self.count = 0;
                }
                match self.count {
                    0 => {
                        self.iir_highpass_al = self.iir_highpass_al * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_al;
                        self.iir_lowpass_al = self.iir_lowpass_al * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_al;
                        self.iir_highpass_bl = self.iir_highpass_bl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_bl;
                        self.iir_lowpass_bl = self.iir_lowpass_bl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_bl;
                        self.iir_highpass_dl = self.iir_highpass_dl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_dl;
                        self.iir_lowpass_dl = self.iir_lowpass_dl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_dl;
                        self.iir_highpass_ar = self.iir_highpass_ar * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_ar;
                        self.iir_lowpass_ar = self.iir_lowpass_ar * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_ar;
                        self.iir_highpass_br = self.iir_highpass_br * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_br;
                        self.iir_lowpass_br = self.iir_lowpass_br * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_br;
                        self.iir_highpass_dr = self.iir_highpass_dr * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_dr;
                        self.iir_lowpass_dr = self.iir_lowpass_dr * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_dr;
                    }
                    1 => {
                        self.iir_highpass_al = self.iir_highpass_al * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_al;
                        self.iir_lowpass_al = self.iir_lowpass_al * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_al;
                        self.iir_highpass_cl = self.iir_highpass_cl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_cl;
                        self.iir_lowpass_cl = self.iir_lowpass_cl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_cl;
                        self.iir_highpass_el = self.iir_highpass_el * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_el;
                        self.iir_lowpass_el = self.iir_lowpass_el * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_el;
                        self.iir_highpass_ar = self.iir_highpass_ar * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_ar;
                        self.iir_lowpass_ar = self.iir_lowpass_ar * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_ar;
                        self.iir_highpass_cr = self.iir_highpass_cr * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_cr;
                        self.iir_lowpass_cr = self.iir_lowpass_cr * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_cr;
                        self.iir_highpass_er = self.iir_highpass_er * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_er;
                        self.iir_lowpass_er = self.iir_lowpass_er * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_er;
                    }
                    2 => {
                        self.iir_highpass_al = self.iir_highpass_al * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_al;
                        self.iir_lowpass_al = self.iir_lowpass_al * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_al;
                        self.iir_highpass_bl = self.iir_highpass_bl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_bl;
                        self.iir_lowpass_bl = self.iir_lowpass_bl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_bl;
                        self.iir_highpass_fl = self.iir_highpass_fl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_fl;
                        self.iir_lowpass_fl = self.iir_lowpass_fl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_fl;
                        self.iir_highpass_ar = self.iir_highpass_ar * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_ar;
                        self.iir_lowpass_ar = self.iir_lowpass_ar * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_ar;
                        self.iir_highpass_br = self.iir_highpass_br * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_br;
                        self.iir_lowpass_br = self.iir_lowpass_br * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_br;
                        self.iir_highpass_fr = self.iir_highpass_fr * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_fr;
                        self.iir_lowpass_fr = self.iir_lowpass_fr * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_fr;
                    }
                    3 => {
                        self.iir_highpass_al = self.iir_highpass_al * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_al;
                        self.iir_lowpass_al = self.iir_lowpass_al * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_al;
                        self.iir_highpass_cl = self.iir_highpass_cl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_cl;
                        self.iir_lowpass_cl = self.iir_lowpass_cl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_cl;
                        self.iir_highpass_dl = self.iir_highpass_dl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_dl;
                        self.iir_lowpass_dl = self.iir_lowpass_dl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_dl;
                        self.iir_highpass_ar = self.iir_highpass_ar * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_ar;
                        self.iir_lowpass_ar = self.iir_lowpass_ar * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_ar;
                        self.iir_highpass_cr = self.iir_highpass_cr * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_cr;
                        self.iir_lowpass_cr = self.iir_lowpass_cr * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_cr;
                        self.iir_highpass_dr = self.iir_highpass_dr * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_dr;
                        self.iir_lowpass_dr = self.iir_lowpass_dr * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_dr;
                    }
                    4 => {
                        self.iir_highpass_al = self.iir_highpass_al * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_al;
                        self.iir_lowpass_al = self.iir_lowpass_al * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_al;
                        self.iir_highpass_bl = self.iir_highpass_bl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_bl;
                        self.iir_lowpass_bl = self.iir_lowpass_bl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_bl;
                        self.iir_highpass_el = self.iir_highpass_el * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_el;
                        self.iir_lowpass_el = self.iir_lowpass_el * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_el;
                        self.iir_highpass_ar = self.iir_highpass_ar * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_ar;
                        self.iir_lowpass_ar = self.iir_lowpass_ar * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_ar;
                        self.iir_highpass_br = self.iir_highpass_br * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_br;
                        self.iir_lowpass_br = self.iir_lowpass_br * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_br;
                        self.iir_highpass_er = self.iir_highpass_er * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_er;
                        self.iir_lowpass_er = self.iir_lowpass_er * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_er;
                    }
                    5 => {
                        self.iir_highpass_al = self.iir_highpass_al * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_al;
                        self.iir_lowpass_al = self.iir_lowpass_al * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_al;
                        self.iir_highpass_cl = self.iir_highpass_cl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_cl;
                        self.iir_lowpass_cl = self.iir_lowpass_cl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_cl;
                        self.iir_highpass_fl = self.iir_highpass_fl * (1.0 - highpass_amount)
                            + input_sample_l * highpass_amount;
                        input_sample_l -= self.iir_highpass_fl;
                        self.iir_lowpass_fl = self.iir_lowpass_fl * (1.0 - lowpass_amount)
                            + input_sample_l * lowpass_amount;
                        input_sample_l = self.iir_lowpass_fl;
                        self.iir_highpass_ar = self.iir_highpass_ar * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_ar;
                        self.iir_lowpass_ar = self.iir_lowpass_ar * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_ar;
                        self.iir_highpass_cr = self.iir_highpass_cr * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_cr;
                        self.iir_lowpass_cr = self.iir_lowpass_cr * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_cr;
                        self.iir_highpass_fr = self.iir_highpass_fr * (1.0 - highpass_amount)
                            + input_sample_r * highpass_amount;
                        input_sample_r -= self.iir_highpass_fr;
                        self.iir_lowpass_fr = self.iir_lowpass_fr * (1.0 - lowpass_amount)
                            + input_sample_r * lowpass_amount;
                        input_sample_r = self.iir_lowpass_fr;
                    }
                    _ => {}
                }
            }
            if engage_comp {
                self.flip = !self.flip;
                input_sample_l *= inputgain;
                inputpos = input_sample_l * fp_old + self.avg_la * fp_new + 1.0;
                self.avg_la = input_sample_l;
                if inputpos < 0.0 {
                    inputpos = 0.0;
                }
                outputpos = inputpos / 2.0;
                if outputpos > 1.0 {
                    outputpos = 1.0;
                }
                inputpos *= inputpos;
                self.targetpos_l *= divisor;
                self.targetpos_l += inputpos * remainder;
                calcpos = f64::powf(1.0 / self.targetpos_l, 2.0);
                inputneg = -input_sample_l * fp_old + self.nvg_la * fp_new + 1.0;
                self.nvg_la = -input_sample_l;
                if inputneg < 0.0 {
                    inputneg = 0.0;
                }
                outputneg = inputneg / 2.0;
                if outputneg > 1.0 {
                    outputneg = 1.0;
                }
                inputneg *= inputneg;
                self.targetneg_l *= divisor;
                self.targetneg_l += inputneg * remainder;
                calcneg = f64::powf(1.0 / self.targetneg_l, 2.0);
                if input_sample_l > 0.0 {
                    if i32::from(true) == i32::from(self.flip) {
                        self.control_apos_l *= divisor;
                        self.control_apos_l += calcpos * remainder;
                    } else {
                        self.control_bpos_l *= divisor;
                        self.control_bpos_l += calcpos * remainder;
                    }
                } else if i32::from(true) == i32::from(self.flip) {
                    self.control_aneg_l *= divisor;
                    self.control_aneg_l += calcneg * remainder;
                } else {
                    self.control_bneg_l *= divisor;
                    self.control_bneg_l += calcneg * remainder;
                }
                if i32::from(true) == i32::from(self.flip) {
                    totalmultiplier =
                        self.control_apos_l * outputpos + self.control_aneg_l * outputneg;
                } else {
                    totalmultiplier =
                        self.control_bpos_l * outputpos + self.control_bneg_l * outputneg;
                }
                input_sample_l *= totalmultiplier;
                input_sample_l /= compoutgain;
                input_sample_r *= inputgain;
                inputpos = input_sample_r * fp_old + self.avg_ra * fp_new + 1.0;
                self.avg_ra = input_sample_r;
                if inputpos < 0.0 {
                    inputpos = 0.0;
                }
                outputpos = inputpos / 2.0;
                if outputpos > 1.0 {
                    outputpos = 1.0;
                }
                inputpos *= inputpos;
                self.targetpos_r *= divisor;
                self.targetpos_r += inputpos * remainder;
                calcpos = f64::powf(1.0 / self.targetpos_r, 2.0);
                inputneg = -input_sample_r * fp_old + self.nvg_ra * fp_new + 1.0;
                self.nvg_ra = -input_sample_r;
                if inputneg < 0.0 {
                    inputneg = 0.0;
                }
                outputneg = inputneg / 2.0;
                if outputneg > 1.0 {
                    outputneg = 1.0;
                }
                inputneg *= inputneg;
                self.targetneg_r *= divisor;
                self.targetneg_r += inputneg * remainder;
                calcneg = f64::powf(1.0 / self.targetneg_r, 2.0);
                if input_sample_r > 0.0 {
                    if i32::from(true) == i32::from(self.flip) {
                        self.control_apos_r *= divisor;
                        self.control_apos_r += calcpos * remainder;
                    } else {
                        self.control_bpos_r *= divisor;
                        self.control_bpos_r += calcpos * remainder;
                    }
                } else if i32::from(true) == i32::from(self.flip) {
                    self.control_aneg_r *= divisor;
                    self.control_aneg_r += calcneg * remainder;
                } else {
                    self.control_bneg_r *= divisor;
                    self.control_bneg_r += calcneg * remainder;
                }
                if i32::from(true) == i32::from(self.flip) {
                    totalmultiplier =
                        self.control_apos_r * outputpos + self.control_aneg_r * outputneg;
                } else {
                    totalmultiplier =
                        self.control_bpos_r * outputpos + self.control_bneg_r * outputneg;
                }
                input_sample_r *= totalmultiplier;
                input_sample_r /= compoutgain;
            }
            if engage_eq {
                self.last2_sample_l = self.last_sample_l;
                self.last_sample_l = input_sample_l;
                self.last2_sample_r = self.last_sample_r;
                self.last_sample_r = input_sample_r;
                self.flipthree += 1;
                if self.flipthree < 1 || self.flipthree > 3 {
                    self.flipthree = 1;
                }
                match self.flipthree {
                    1 => {
                        self.triplet_factor_l = self.last2_sample_l - input_sample_l;
                        self.triplet_la += self.triplet_factor_l;
                        self.triplet_lc -= self.triplet_factor_l;
                        self.triplet_factor_l = self.triplet_la * triplet_intensity;
                        self.iir_high_sample_lc = self.iir_high_sample_lc * (1.0 - iir_amount_a)
                            + input_sample_l * iir_amount_a;
                        high_sample_l = input_sample_l - self.iir_high_sample_lc;
                        self.iir_low_sample_lc = self.iir_low_sample_lc * (1.0 - iir_amount_b)
                            + input_sample_l * iir_amount_b;
                        bass_sample_l = self.iir_low_sample_lc;
                        self.triplet_factor_r = self.last2_sample_r - input_sample_r;
                        self.triplet_ra += self.triplet_factor_r;
                        self.triplet_rc -= self.triplet_factor_r;
                        self.triplet_factor_r = self.triplet_ra * triplet_intensity;
                        self.iir_high_sample_rc = self.iir_high_sample_rc * (1.0 - iir_amount_a)
                            + input_sample_r * iir_amount_a;
                        high_sample_r = input_sample_r - self.iir_high_sample_rc;
                        self.iir_low_sample_rc = self.iir_low_sample_rc * (1.0 - iir_amount_b)
                            + input_sample_r * iir_amount_b;
                        bass_sample_r = self.iir_low_sample_rc;
                    }
                    2 => {
                        self.triplet_factor_l = self.last2_sample_l - input_sample_l;
                        self.triplet_lb += self.triplet_factor_l;
                        self.triplet_la -= self.triplet_factor_l;
                        self.triplet_factor_l = self.triplet_lb * triplet_intensity;
                        self.iir_high_sample_ld = self.iir_high_sample_ld * (1.0 - iir_amount_a)
                            + input_sample_l * iir_amount_a;
                        high_sample_l = input_sample_l - self.iir_high_sample_ld;
                        self.iir_low_sample_ld = self.iir_low_sample_ld * (1.0 - iir_amount_b)
                            + input_sample_l * iir_amount_b;
                        bass_sample_l = self.iir_low_sample_ld;
                        self.triplet_factor_r = self.last2_sample_r - input_sample_r;
                        self.triplet_rb += self.triplet_factor_r;
                        self.triplet_ra -= self.triplet_factor_r;
                        self.triplet_factor_r = self.triplet_rb * triplet_intensity;
                        self.iir_high_sample_rd = self.iir_high_sample_rd * (1.0 - iir_amount_a)
                            + input_sample_r * iir_amount_a;
                        high_sample_r = input_sample_r - self.iir_high_sample_rd;
                        self.iir_low_sample_rd = self.iir_low_sample_rd * (1.0 - iir_amount_b)
                            + input_sample_r * iir_amount_b;
                        bass_sample_r = self.iir_low_sample_rd;
                    }
                    3 => {
                        self.triplet_factor_l = self.last2_sample_l - input_sample_l;
                        self.triplet_lc += self.triplet_factor_l;
                        self.triplet_lb -= self.triplet_factor_l;
                        self.triplet_factor_l = self.triplet_lc * triplet_intensity;
                        self.iir_high_sample_le = self.iir_high_sample_le * (1.0 - iir_amount_a)
                            + input_sample_l * iir_amount_a;
                        high_sample_l = input_sample_l - self.iir_high_sample_le;
                        self.iir_low_sample_le = self.iir_low_sample_le * (1.0 - iir_amount_b)
                            + input_sample_l * iir_amount_b;
                        bass_sample_l = self.iir_low_sample_le;
                        self.triplet_factor_r = self.last2_sample_r - input_sample_r;
                        self.triplet_rc += self.triplet_factor_r;
                        self.triplet_rb -= self.triplet_factor_r;
                        self.triplet_factor_r = self.triplet_rc * triplet_intensity;
                        self.iir_high_sample_re = self.iir_high_sample_re * (1.0 - iir_amount_a)
                            + input_sample_r * iir_amount_a;
                        high_sample_r = input_sample_r - self.iir_high_sample_re;
                        self.iir_low_sample_re = self.iir_low_sample_re * (1.0 - iir_amount_b)
                            + input_sample_r * iir_amount_b;
                        bass_sample_r = self.iir_low_sample_re;
                    }
                    _ => {}
                }
                self.triplet_la /= 2.0;
                self.triplet_lb /= 2.0;
                self.triplet_lc /= 2.0;
                high_sample_l += self.triplet_factor_l;
                self.triplet_ra /= 2.0;
                self.triplet_rb /= 2.0;
                self.triplet_rc /= 2.0;
                high_sample_r += self.triplet_factor_r;
                if self.flip {
                    self.iir_high_sample_la = self.iir_high_sample_la * (1.0 - iir_amount_a)
                        + high_sample_l * iir_amount_a;
                    high_sample_l -= self.iir_high_sample_la;
                    self.iir_low_sample_la = self.iir_low_sample_la * (1.0 - iir_amount_b)
                        + bass_sample_l * iir_amount_b;
                    bass_sample_l = self.iir_low_sample_la;
                    self.iir_high_sample_ra = self.iir_high_sample_ra * (1.0 - iir_amount_a)
                        + high_sample_r * iir_amount_a;
                    high_sample_r -= self.iir_high_sample_ra;
                    self.iir_low_sample_ra = self.iir_low_sample_ra * (1.0 - iir_amount_b)
                        + bass_sample_r * iir_amount_b;
                    bass_sample_r = self.iir_low_sample_ra;
                } else {
                    self.iir_high_sample_lb = self.iir_high_sample_lb * (1.0 - iir_amount_a)
                        + high_sample_l * iir_amount_a;
                    high_sample_l -= self.iir_high_sample_lb;
                    self.iir_low_sample_lb = self.iir_low_sample_lb * (1.0 - iir_amount_b)
                        + bass_sample_l * iir_amount_b;
                    bass_sample_l = self.iir_low_sample_lb;
                    self.iir_high_sample_rb = self.iir_high_sample_rb * (1.0 - iir_amount_a)
                        + high_sample_r * iir_amount_a;
                    high_sample_r -= self.iir_high_sample_rb;
                    self.iir_low_sample_rb = self.iir_low_sample_rb * (1.0 - iir_amount_b)
                        + bass_sample_r * iir_amount_b;
                    bass_sample_r = self.iir_low_sample_rb;
                }
                self.iir_high_sample_l =
                    self.iir_high_sample_l * (1.0 - iir_amount_a) + high_sample_l * iir_amount_a;
                high_sample_l -= self.iir_high_sample_l;
                self.iir_low_sample_l =
                    self.iir_low_sample_l * (1.0 - iir_amount_b) + bass_sample_l * iir_amount_b;
                bass_sample_l = self.iir_low_sample_l;
                self.iir_high_sample_r =
                    self.iir_high_sample_r * (1.0 - iir_amount_a) + high_sample_r * iir_amount_a;
                high_sample_r -= self.iir_high_sample_r;
                self.iir_low_sample_r =
                    self.iir_low_sample_r * (1.0 - iir_amount_b) + bass_sample_r * iir_amount_b;
                bass_sample_r = self.iir_low_sample_r;
                mid_sample_l = input_sample_l - bass_sample_l - high_sample_l;
                mid_sample_r = input_sample_r - bass_sample_r - high_sample_r;
                high_sample_l *= density_a + 1.0;
                bridgerectifier = f64::abs(high_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_a > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if high_sample_l > 0.0 {
                    high_sample_l = high_sample_l * (1.0 - out_a) + bridgerectifier * out_a;
                } else {
                    high_sample_l = high_sample_l * (1.0 - out_a) - bridgerectifier * out_a;
                }
                high_sample_r *= density_a + 1.0;
                bridgerectifier = f64::abs(high_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_a > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if high_sample_r > 0.0 {
                    high_sample_r = high_sample_r * (1.0 - out_a) + bridgerectifier * out_a;
                } else {
                    high_sample_r = high_sample_r * (1.0 - out_a) - bridgerectifier * out_a;
                }
                mid_sample_l *= density_b + 1.0;
                bridgerectifier = f64::abs(mid_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_b > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if mid_sample_l > 0.0 {
                    mid_sample_l = mid_sample_l * (1.0 - out_b) + bridgerectifier * out_b;
                } else {
                    mid_sample_l = mid_sample_l * (1.0 - out_b) - bridgerectifier * out_b;
                }
                mid_sample_r *= density_b + 1.0;
                bridgerectifier = f64::abs(mid_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_b > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if mid_sample_r > 0.0 {
                    mid_sample_r = mid_sample_r * (1.0 - out_b) + bridgerectifier * out_b;
                } else {
                    mid_sample_r = mid_sample_r * (1.0 - out_b) - bridgerectifier * out_b;
                }
                bass_sample_l *= density_c + 1.0;
                bridgerectifier = f64::abs(bass_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_c > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if bass_sample_l > 0.0 {
                    bass_sample_l = bass_sample_l * (1.0 - out_c) + bridgerectifier * out_c;
                } else {
                    bass_sample_l = bass_sample_l * (1.0 - out_c) - bridgerectifier * out_c;
                }
                bass_sample_r *= density_c + 1.0;
                bridgerectifier = f64::abs(bass_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_c > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if bass_sample_r > 0.0 {
                    bass_sample_r = bass_sample_r * (1.0 - out_c) + bridgerectifier * out_c;
                } else {
                    bass_sample_r = bass_sample_r * (1.0 - out_c) - bridgerectifier * out_c;
                }
                input_sample_l = mid_sample_l;
                input_sample_l += high_sample_l;
                input_sample_l += bass_sample_l;
                input_sample_r = mid_sample_r;
                input_sample_r += high_sample_r;
                input_sample_r += bass_sample_r;
            }
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
                let raw_sample_l: f64 = input_sample_l;
                let raw_sample_r: f64 = input_sample_r;
                input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                let phat_sample_l = f64::sin(input_sample_l * 1.57079633);
                let phat_sample_r = f64::sin(input_sample_r * 1.57079633);
                input_sample_l *= 1.2533141373155;
                input_sample_r *= 1.2533141373155;
                let dist_sample_l: f64 = f64::sin(input_sample_l * f64::abs(input_sample_l))
                    / (if f64::abs(input_sample_l) == 0.0 {
                        1.0
                    } else {
                        f64::abs(input_sample_l)
                    });
                let dist_sample_r: f64 = f64::sin(input_sample_r * f64::abs(input_sample_r))
                    / (if f64::abs(input_sample_r) == 0.0 {
                        1.0
                    } else {
                        f64::abs(input_sample_r)
                    });
                input_sample_l = dist_sample_l;
                input_sample_r = dist_sample_r;
                if density < 1.0 {
                    input_sample_l = raw_sample_l * (1.0 - density) + dist_sample_l * density;
                    input_sample_r = raw_sample_r * (1.0 - density) + dist_sample_r * density;
                }
                if phattity > 0.0 {
                    input_sample_l = input_sample_l * (1.0 - phattity) + phat_sample_l * phattity;
                    input_sample_r = input_sample_r * (1.0 - phattity) + phat_sample_r * phattity;
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
