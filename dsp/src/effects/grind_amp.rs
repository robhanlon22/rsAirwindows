//! GrindAmp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "GrindAmp",
    "rsgrda",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Tone", 0.5),
        Parameter::new("Output", 0.8),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    smooth_al: f64,
    smooth_bl: f64,
    smooth_cl: f64,
    smooth_dl: f64,
    smooth_el: f64,
    smooth_fl: f64,
    smooth_gl: f64,
    smooth_hl: f64,
    smooth_il: f64,
    smooth_jl: f64,
    smooth_kl: f64,
    second_al: f64,
    second_bl: f64,
    second_cl: f64,
    second_dl: f64,
    second_el: f64,
    second_fl: f64,
    second_gl: f64,
    second_hl: f64,
    second_il: f64,
    second_jl: f64,
    second_kl: f64,
    third_al: f64,
    third_bl: f64,
    third_cl: f64,
    third_dl: f64,
    third_el: f64,
    third_fl: f64,
    third_gl: f64,
    third_hl: f64,
    third_il: f64,
    third_jl: f64,
    third_kl: f64,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_cl: f64,
    iir_sample_dl: f64,
    iir_sample_el: f64,
    iir_sample_fl: f64,
    iir_sample_gl: f64,
    iir_sample_hl: f64,
    iir_sample_il: f64,
    store_sample_l: f64,
    smooth_ar: f64,
    smooth_br: f64,
    smooth_cr: f64,
    smooth_dr: f64,
    smooth_er: f64,
    smooth_fr: f64,
    smooth_gr: f64,
    smooth_hr: f64,
    smooth_ir: f64,
    smooth_jr: f64,
    smooth_kr: f64,
    second_ar: f64,
    second_br: f64,
    second_cr: f64,
    second_dr: f64,
    second_er: f64,
    second_fr: f64,
    second_gr: f64,
    second_hr: f64,
    second_ir: f64,
    second_jr: f64,
    second_kr: f64,
    third_ar: f64,
    third_br: f64,
    third_cr: f64,
    third_dr: f64,
    third_er: f64,
    third_fr: f64,
    third_gr: f64,
    third_hr: f64,
    third_ir: f64,
    third_jr: f64,
    third_kr: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    iir_sample_er: f64,
    iir_sample_fr: f64,
    iir_sample_gr: f64,
    iir_sample_hr: f64,
    iir_sample_ir: f64,
    store_sample_r: f64,
    b_l: [f64; 90],
    last_cab_sample_l: f64,
    smooth_cab_al: f64,
    smooth_cab_bl: f64,
    b_r: [f64; 90],
    last_cab_sample_r: f64,
    smooth_cab_ar: f64,
    smooth_cab_br: f64,
    last_ref_l: [f64; 10],
    last_ref_r: [f64; 10],
    cycle: i32,
    fix_a: crate::biquad::Stereo,
    fix_b: crate::biquad::Stereo,
    fix_c: crate::biquad::Stereo,
    fix_d: crate::biquad::Stereo,
    fix_e: crate::biquad::Stereo,
    fix_f: crate::biquad::Stereo,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            smooth_al: 0.0,
            smooth_bl: 0.0,
            smooth_cl: 0.0,
            smooth_dl: 0.0,
            smooth_el: 0.0,
            smooth_fl: 0.0,
            smooth_gl: 0.0,
            smooth_hl: 0.0,
            smooth_il: 0.0,
            smooth_jl: 0.0,
            smooth_kl: 0.0,
            second_al: 0.0,
            second_bl: 0.0,
            second_cl: 0.0,
            second_dl: 0.0,
            second_el: 0.0,
            second_fl: 0.0,
            second_gl: 0.0,
            second_hl: 0.0,
            second_il: 0.0,
            second_jl: 0.0,
            second_kl: 0.0,
            third_al: 0.0,
            third_bl: 0.0,
            third_cl: 0.0,
            third_dl: 0.0,
            third_el: 0.0,
            third_fl: 0.0,
            third_gl: 0.0,
            third_hl: 0.0,
            third_il: 0.0,
            third_jl: 0.0,
            third_kl: 0.0,
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_cl: 0.0,
            iir_sample_dl: 0.0,
            iir_sample_el: 0.0,
            iir_sample_fl: 0.0,
            iir_sample_gl: 0.0,
            iir_sample_hl: 0.0,
            iir_sample_il: 0.0,
            store_sample_l: 0.0,
            smooth_ar: 0.0,
            smooth_br: 0.0,
            smooth_cr: 0.0,
            smooth_dr: 0.0,
            smooth_er: 0.0,
            smooth_fr: 0.0,
            smooth_gr: 0.0,
            smooth_hr: 0.0,
            smooth_ir: 0.0,
            smooth_jr: 0.0,
            smooth_kr: 0.0,
            second_ar: 0.0,
            second_br: 0.0,
            second_cr: 0.0,
            second_dr: 0.0,
            second_er: 0.0,
            second_fr: 0.0,
            second_gr: 0.0,
            second_hr: 0.0,
            second_ir: 0.0,
            second_jr: 0.0,
            second_kr: 0.0,
            third_ar: 0.0,
            third_br: 0.0,
            third_cr: 0.0,
            third_dr: 0.0,
            third_er: 0.0,
            third_fr: 0.0,
            third_gr: 0.0,
            third_hr: 0.0,
            third_ir: 0.0,
            third_jr: 0.0,
            third_kr: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            iir_sample_cr: 0.0,
            iir_sample_dr: 0.0,
            iir_sample_er: 0.0,
            iir_sample_fr: 0.0,
            iir_sample_gr: 0.0,
            iir_sample_hr: 0.0,
            iir_sample_ir: 0.0,
            store_sample_r: 0.0,
            b_l: [0.0; 90],
            last_cab_sample_l: 0.0,
            smooth_cab_al: 0.0,
            smooth_cab_bl: 0.0,
            b_r: [0.0; 90],
            last_cab_sample_r: 0.0,
            smooth_cab_ar: 0.0,
            smooth_cab_br: 0.0,
            last_ref_l: [0.0; 10],
            last_ref_r: [0.0; 10],
            cycle: 0,
            fix_a: Default::default(),
            fix_b: Default::default(),
            fix_c: Default::default(),
            fix_d: Default::default(),
            fix_e: Default::default(),
            fix_f: Default::default(),
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_tone, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let inputlevel = f64::powf(f64::from(control_gain), 2.0);
        let samplerate: f64 = sample_rate;
        let mut trim_eq: f64 = 1.1 - f64::from(control_tone);
        let tone_eq: f64 = trim_eq / 1.2;
        trim_eq /= 50.0;
        trim_eq += 0.165;
        let eq: f64 = (trim_eq - tone_eq / 6.1) / samplerate * 22050.0;
        let beq: f64 = (trim_eq + tone_eq / 2.1) / samplerate * 22050.0;
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let bassdrive: f64 = 1.57079633 * (2.5 - tone_eq);
        let mut cutoff: f64 = (18000.0 + f64::from(control_tone) * 1000.0) / sample_rate;
        cutoff = cutoff.clamp(0.001, 0.49);
        self.fix_f.freq = {
            self.fix_e.freq = {
                self.fix_d.freq = {
                    self.fix_c.freq = {
                        self.fix_a.freq = cutoff;
                        self.fix_b.freq = self.fix_a.freq;
                        self.fix_b.freq
                    };
                    self.fix_c.freq
                };
                self.fix_d.freq
            };
            self.fix_e.freq
        };
        self.fix_a.reso = 4.46570214;
        self.fix_b.reso = 1.51387132;
        self.fix_c.reso = 0.93979296;
        self.fix_d.reso = 0.70710678;
        self.fix_e.reso = 0.52972649;
        self.fix_f.reso = 0.50316379;
        self.fix_a.tune_lowpass();
        self.fix_b.tune_lowpass();
        self.fix_c.tune_lowpass();
        self.fix_d.tune_lowpass();
        self.fix_e.tune_lowpass();
        self.fix_f.tune_lowpass();
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            let mut out_sample: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
            self.iir_sample_al = self.iir_sample_al * (1.0 - eq) + input_sample_l * eq;
            input_sample_l -= self.iir_sample_al * 0.92;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            let mut bridgerectifier = f64::abs(input_sample_l);
            let mut inverse: f64 = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_al
                + self.second_al * inverse
                + self.third_al * bridgerectifier
                + input_sample_l;
            self.third_al = self.second_al;
            self.second_al = self.smooth_al;
            self.smooth_al = input_sample_l;
            let mut basscatch_l: f64 = {
                input_sample_l = bridgerectifier;
                input_sample_l
            };
            input_sample_r *= inputlevel;
            self.iir_sample_ar = self.iir_sample_ar * (1.0 - eq) + input_sample_r * eq;
            input_sample_r -= self.iir_sample_ar * 0.92;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(input_sample_r);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_ar
                + self.second_ar * inverse
                + self.third_ar * bridgerectifier
                + input_sample_r;
            self.third_ar = self.second_ar;
            self.second_ar = self.smooth_ar;
            self.smooth_ar = input_sample_r;
            let mut basscatch_r: f64 = {
                input_sample_r = bridgerectifier;
                input_sample_r
            };
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
            self.iir_sample_bl = self.iir_sample_bl * (1.0 - eq) + input_sample_l * eq;
            input_sample_l -= self.iir_sample_bl * 0.79;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(input_sample_l);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_bl
                + self.second_bl * inverse
                + self.third_bl * bridgerectifier
                + input_sample_l;
            self.third_bl = self.second_bl;
            self.second_bl = self.smooth_bl;
            self.smooth_bl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel;
            self.iir_sample_br = self.iir_sample_br * (1.0 - eq) + input_sample_r * eq;
            input_sample_r -= self.iir_sample_br * 0.79;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(input_sample_r);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_br
                + self.second_br * inverse
                + self.third_br * bridgerectifier
                + input_sample_r;
            self.third_br = self.second_br;
            self.second_br = self.smooth_br;
            self.smooth_br = input_sample_r;
            input_sample_r = bridgerectifier;
            self.iir_sample_cl = self.iir_sample_cl * (1.0 - beq) + basscatch_l * beq;
            basscatch_l = self.iir_sample_cl * bassdrive;
            bridgerectifier = f64::abs(basscatch_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_l > 0.0 {
                basscatch_l = bridgerectifier;
            } else {
                basscatch_l = -bridgerectifier;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_cl
                + self.second_cl * inverse
                + self.third_cl * bridgerectifier
                + input_sample_l;
            self.third_cl = self.second_cl;
            self.second_cl = self.smooth_cl;
            self.smooth_cl = input_sample_l;
            input_sample_l = bridgerectifier;
            self.iir_sample_cr = self.iir_sample_cr * (1.0 - beq) + basscatch_r * beq;
            basscatch_r = self.iir_sample_cr * bassdrive;
            bridgerectifier = f64::abs(basscatch_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_r > 0.0 {
                basscatch_r = bridgerectifier;
            } else {
                basscatch_r = -bridgerectifier;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_cr
                + self.second_cr * inverse
                + self.third_cr * bridgerectifier
                + input_sample_r;
            self.third_cr = self.second_cr;
            self.second_cr = self.smooth_cr;
            self.smooth_cr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_c.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_c.right(input_sample_r);
            input_sample_r = out_sample;
            self.iir_sample_dl = self.iir_sample_dl * (1.0 - beq) + basscatch_l * beq;
            basscatch_l = self.iir_sample_dl * bassdrive;
            bridgerectifier = f64::abs(basscatch_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_l > 0.0 {
                basscatch_l = bridgerectifier;
            } else {
                basscatch_l = -bridgerectifier;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_dl
                + self.second_dl * inverse
                + self.third_dl * bridgerectifier
                + input_sample_l;
            self.third_dl = self.second_dl;
            self.second_dl = self.smooth_dl;
            self.smooth_dl = input_sample_l;
            input_sample_l = bridgerectifier;
            self.iir_sample_dr = self.iir_sample_dr * (1.0 - beq) + basscatch_r * beq;
            basscatch_r = self.iir_sample_dr * bassdrive;
            bridgerectifier = f64::abs(basscatch_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_r > 0.0 {
                basscatch_r = bridgerectifier;
            } else {
                basscatch_r = -bridgerectifier;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_dr
                + self.second_dr * inverse
                + self.third_dr * bridgerectifier
                + input_sample_r;
            self.third_dr = self.second_dr;
            self.second_dr = self.smooth_dr;
            self.smooth_dr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            self.iir_sample_el = self.iir_sample_el * (1.0 - beq) + basscatch_l * beq;
            basscatch_l = self.iir_sample_el * bassdrive;
            bridgerectifier = f64::abs(basscatch_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_l > 0.0 {
                basscatch_l = bridgerectifier;
            } else {
                basscatch_l = -bridgerectifier;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_el
                + self.second_el * inverse
                + self.third_el * bridgerectifier
                + input_sample_l;
            self.third_el = self.second_el;
            self.second_el = self.smooth_el;
            self.smooth_el = input_sample_l;
            input_sample_l = bridgerectifier;
            self.iir_sample_er = self.iir_sample_er * (1.0 - beq) + basscatch_r * beq;
            basscatch_r = self.iir_sample_er * bassdrive;
            bridgerectifier = f64::abs(basscatch_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_r > 0.0 {
                basscatch_r = bridgerectifier;
            } else {
                basscatch_r = -bridgerectifier;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_er
                + self.second_er * inverse
                + self.third_er * bridgerectifier
                + input_sample_r;
            self.third_er = self.second_er;
            self.second_er = self.smooth_er;
            self.smooth_er = input_sample_r;
            input_sample_r = bridgerectifier;
            self.iir_sample_fl = self.iir_sample_fl * (1.0 - beq) + basscatch_l * beq;
            basscatch_l = self.iir_sample_fl * bassdrive;
            bridgerectifier = f64::abs(basscatch_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_l > 0.0 {
                basscatch_l = bridgerectifier;
            } else {
                basscatch_l = -bridgerectifier;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_fl
                + self.second_fl * inverse
                + self.third_fl * bridgerectifier
                + input_sample_l;
            self.third_fl = self.second_fl;
            self.second_fl = self.smooth_fl;
            self.smooth_fl = input_sample_l;
            input_sample_l = bridgerectifier;
            self.iir_sample_fr = self.iir_sample_fr * (1.0 - beq) + basscatch_r * beq;
            basscatch_r = self.iir_sample_fr * bassdrive;
            bridgerectifier = f64::abs(basscatch_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_r > 0.0 {
                basscatch_r = bridgerectifier;
            } else {
                basscatch_r = -bridgerectifier;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_fr
                + self.second_fr * inverse
                + self.third_fr * bridgerectifier
                + input_sample_r;
            self.third_fr = self.second_fr;
            self.second_fr = self.smooth_fr;
            self.smooth_fr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            self.iir_sample_gl = self.iir_sample_gl * (1.0 - beq) + basscatch_l * beq;
            basscatch_l = self.iir_sample_gl * bassdrive;
            bridgerectifier = f64::abs(basscatch_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_l > 0.0 {
                basscatch_l = bridgerectifier;
            } else {
                basscatch_l = -bridgerectifier;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_gl
                + self.second_gl * inverse
                + self.third_gl * bridgerectifier
                + input_sample_l;
            self.third_gl = self.second_gl;
            self.second_gl = self.smooth_gl;
            self.smooth_gl = input_sample_l;
            input_sample_l = bridgerectifier;
            self.iir_sample_gr = self.iir_sample_gr * (1.0 - beq) + basscatch_r * beq;
            basscatch_r = self.iir_sample_gr * bassdrive;
            bridgerectifier = f64::abs(basscatch_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_r > 0.0 {
                basscatch_r = bridgerectifier;
            } else {
                basscatch_r = -bridgerectifier;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_gr
                + self.second_gr * inverse
                + self.third_gr * bridgerectifier
                + input_sample_r;
            self.third_gr = self.second_gr;
            self.second_gr = self.smooth_gr;
            self.smooth_gr = input_sample_r;
            input_sample_r = bridgerectifier;
            self.iir_sample_hl = self.iir_sample_hl * (1.0 - beq) + basscatch_l * beq;
            basscatch_l = self.iir_sample_hl * bassdrive;
            bridgerectifier = f64::abs(basscatch_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_l > 0.0 {
                basscatch_l = bridgerectifier;
            } else {
                basscatch_l = -bridgerectifier;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_hl
                + self.second_hl * inverse
                + self.third_hl * bridgerectifier
                + input_sample_l;
            self.third_hl = self.second_hl;
            self.second_hl = self.smooth_hl;
            self.smooth_hl = input_sample_l;
            input_sample_l = bridgerectifier;
            self.iir_sample_hr = self.iir_sample_hr * (1.0 - beq) + basscatch_r * beq;
            basscatch_r = self.iir_sample_hr * bassdrive;
            bridgerectifier = f64::abs(basscatch_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_r > 0.0 {
                basscatch_r = bridgerectifier;
            } else {
                basscatch_r = -bridgerectifier;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_hr
                + self.second_hr * inverse
                + self.third_hr * bridgerectifier
                + input_sample_r;
            self.third_hr = self.second_hr;
            self.second_hr = self.smooth_hr;
            self.smooth_hr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_f.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_f.right(input_sample_r);
            input_sample_r = out_sample;
            self.iir_sample_il = self.iir_sample_il * (1.0 - beq) + basscatch_l * beq;
            basscatch_l = self.iir_sample_il * bassdrive;
            bridgerectifier = f64::abs(basscatch_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_l > 0.0 {
                basscatch_l = bridgerectifier;
            } else {
                basscatch_l = -bridgerectifier;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_il
                + self.second_il * inverse
                + self.third_il * bridgerectifier
                + input_sample_l;
            self.third_il = self.second_il;
            self.second_il = self.smooth_il;
            self.smooth_il = input_sample_l;
            input_sample_l = bridgerectifier;
            bridgerectifier = f64::abs(input_sample_l);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_jl
                + self.second_jl * inverse
                + self.third_jl * bridgerectifier
                + input_sample_l;
            self.third_jl = self.second_jl;
            self.second_jl = self.smooth_jl;
            self.smooth_jl = input_sample_l;
            input_sample_l = bridgerectifier;
            bridgerectifier = f64::abs(input_sample_l);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_kl
                + self.second_kl * inverse
                + self.third_kl * bridgerectifier
                + input_sample_l;
            self.third_kl = self.second_kl;
            self.second_kl = self.smooth_kl;
            self.smooth_kl = input_sample_l;
            input_sample_l = bridgerectifier;
            self.iir_sample_ir = self.iir_sample_ir * (1.0 - beq) + basscatch_r * beq;
            basscatch_r = self.iir_sample_ir * bassdrive;
            bridgerectifier = f64::abs(basscatch_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if basscatch_r > 0.0 {
                basscatch_r = bridgerectifier;
            } else {
                basscatch_r = -bridgerectifier;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_ir
                + self.second_ir * inverse
                + self.third_ir * bridgerectifier
                + input_sample_r;
            self.third_ir = self.second_ir;
            self.second_ir = self.smooth_ir;
            self.smooth_ir = input_sample_r;
            input_sample_r = bridgerectifier;
            bridgerectifier = f64::abs(input_sample_r);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_jr
                + self.second_jr * inverse
                + self.third_jr * bridgerectifier
                + input_sample_r;
            self.third_jr = self.second_jr;
            self.second_jr = self.smooth_jr;
            self.smooth_jr = input_sample_r;
            input_sample_r = bridgerectifier;
            bridgerectifier = f64::abs(input_sample_r);
            inverse = (bridgerectifier + 1.0) / 2.0;
            bridgerectifier = self.smooth_kr
                + self.second_kr * inverse
                + self.third_kr * bridgerectifier
                + input_sample_r;
            self.third_kr = self.second_kr;
            self.second_kr = self.smooth_kr;
            self.smooth_kr = input_sample_r;
            input_sample_r = bridgerectifier;
            basscatch_l /= 2.0;
            input_sample_l = input_sample_l * tone_eq + basscatch_l;
            basscatch_r /= 2.0;
            input_sample_r = input_sample_r * tone_eq + basscatch_r;
            bridgerectifier = f64::abs(input_sample_l * outputlevel);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            input_sample_l += basscatch_l;
            input_sample_l /= 1.0 + tone_eq;
            bridgerectifier = f64::abs(input_sample_r * outputlevel);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            input_sample_r += basscatch_r;
            input_sample_r /= 1.0 + tone_eq;
            let mut randy: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.061;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.061;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.store_sample_r * randy) * outputlevel;
            self.store_sample_r = input_sample_r;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.cycle += 1;
            if self.cycle == cycle_end {
                let mut temp: f64 = (input_sample_l + self.smooth_cab_al) / 3.0;
                self.smooth_cab_al = input_sample_l;
                input_sample_l = temp;
                self.b_l[83] = self.b_l[82];
                self.b_l[82] = self.b_l[81];
                self.b_l[81] = self.b_l[80];
                self.b_l[80] = self.b_l[79];
                self.b_l[79] = self.b_l[78];
                self.b_l[78] = self.b_l[77];
                self.b_l[77] = self.b_l[76];
                self.b_l[76] = self.b_l[75];
                self.b_l[75] = self.b_l[74];
                self.b_l[74] = self.b_l[73];
                self.b_l[73] = self.b_l[72];
                self.b_l[72] = self.b_l[71];
                self.b_l[71] = self.b_l[70];
                self.b_l[70] = self.b_l[69];
                self.b_l[69] = self.b_l[68];
                self.b_l[68] = self.b_l[67];
                self.b_l[67] = self.b_l[66];
                self.b_l[66] = self.b_l[65];
                self.b_l[65] = self.b_l[64];
                self.b_l[64] = self.b_l[63];
                self.b_l[63] = self.b_l[62];
                self.b_l[62] = self.b_l[61];
                self.b_l[61] = self.b_l[60];
                self.b_l[60] = self.b_l[59];
                self.b_l[59] = self.b_l[58];
                self.b_l[58] = self.b_l[57];
                self.b_l[57] = self.b_l[56];
                self.b_l[56] = self.b_l[55];
                self.b_l[55] = self.b_l[54];
                self.b_l[54] = self.b_l[53];
                self.b_l[53] = self.b_l[52];
                self.b_l[52] = self.b_l[51];
                self.b_l[51] = self.b_l[50];
                self.b_l[50] = self.b_l[49];
                self.b_l[49] = self.b_l[48];
                self.b_l[48] = self.b_l[47];
                self.b_l[47] = self.b_l[46];
                self.b_l[46] = self.b_l[45];
                self.b_l[45] = self.b_l[44];
                self.b_l[44] = self.b_l[43];
                self.b_l[43] = self.b_l[42];
                self.b_l[42] = self.b_l[41];
                self.b_l[41] = self.b_l[40];
                self.b_l[40] = self.b_l[39];
                self.b_l[39] = self.b_l[38];
                self.b_l[38] = self.b_l[37];
                self.b_l[37] = self.b_l[36];
                self.b_l[36] = self.b_l[35];
                self.b_l[35] = self.b_l[34];
                self.b_l[34] = self.b_l[33];
                self.b_l[33] = self.b_l[32];
                self.b_l[32] = self.b_l[31];
                self.b_l[31] = self.b_l[30];
                self.b_l[30] = self.b_l[29];
                self.b_l[29] = self.b_l[28];
                self.b_l[28] = self.b_l[27];
                self.b_l[27] = self.b_l[26];
                self.b_l[26] = self.b_l[25];
                self.b_l[25] = self.b_l[24];
                self.b_l[24] = self.b_l[23];
                self.b_l[23] = self.b_l[22];
                self.b_l[22] = self.b_l[21];
                self.b_l[21] = self.b_l[20];
                self.b_l[20] = self.b_l[19];
                self.b_l[19] = self.b_l[18];
                self.b_l[18] = self.b_l[17];
                self.b_l[17] = self.b_l[16];
                self.b_l[16] = self.b_l[15];
                self.b_l[15] = self.b_l[14];
                self.b_l[14] = self.b_l[13];
                self.b_l[13] = self.b_l[12];
                self.b_l[12] = self.b_l[11];
                self.b_l[11] = self.b_l[10];
                self.b_l[10] = self.b_l[9];
                self.b_l[9] = self.b_l[8];
                self.b_l[8] = self.b_l[7];
                self.b_l[7] = self.b_l[6];
                self.b_l[6] = self.b_l[5];
                self.b_l[5] = self.b_l[4];
                self.b_l[4] = self.b_l[3];
                self.b_l[3] = self.b_l[2];
                self.b_l[2] = self.b_l[1];
                self.b_l[1] = self.b_l[0];
                self.b_l[0] = input_sample_l;
                input_sample_l += self.b_l[1]
                    * (1.2955048161047513 + 0.19713872057074355 * f64::abs(self.b_l[1]));
                input_sample_l += self.b_l[2]
                    * (1.4230256989546262 + 0.30599505521284787 * f64::abs(self.b_l[2]));
                input_sample_l += self.b_l[3]
                    * (1.2872819580419756 + 0.23168333460446133 * f64::abs(self.b_l[3]));
                input_sample_l += self.b_l[4]
                    * (0.8855378429082269 + 0.14263256172918892 * f64::abs(self.b_l[4]));
                input_sample_l +=
                    self.b_l[5] * (0.3712905491843232 + 0.0015004094420592 * f64::abs(self.b_l[5]));
                input_sample_l -=
                    self.b_l[6] * (0.1215095941255632 + 0.3277627362056911 * f64::abs(self.b_l[6]));
                input_sample_l -= self.b_l[7]
                    * (0.44900065463203775 + 0.7410121492529882 * f64::abs(self.b_l[7]));
                input_sample_l -=
                    self.b_l[8] * (0.5405878190818648 + 1.0782170745900839 * f64::abs(self.b_l[8]));
                input_sample_l -=
                    self.b_l[9] * (0.4936196640179139 + 1.235401090148505 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.39819495093078133 + 1.1124721373091775 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.3137927998543552 + 0.803303603596383 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.30744359242808555 + 0.42132528876858205 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.33943170284673974 + 0.09183418349389982 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.3383877511928639 - 0.06453051658561271 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.30682305697961665 - 0.09549380253249232 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.23408741339295336 - 0.08083404732361277 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.10411746814025019 + 0.0025365128124578 * f64::abs(self.b_l[17]));
                input_sample_l += self.b_l[18]
                    * (0.00133623776084696 - 0.0444726787086582 * f64::abs(self.b_l[18]));
                input_sample_l += self.b_l[19]
                    * (0.02461903992114161 + 0.0753067173265555 * f64::abs(self.b_l[19]));
                input_sample_l += self.b_l[20]
                    * (0.02086715842475373 + 0.227958602368049 * f64::abs(self.b_l[20]));
                input_sample_l += self.b_l[21]
                    * (0.02761433637100917 + 0.26108320417844094 * f64::abs(self.b_l[21]));
                input_sample_l += self.b_l[22]
                    * (0.04475285369162533 + 0.19160705011061663 * f64::abs(self.b_l[22]));
                input_sample_l += self.b_l[23]
                    * (0.09447338372862381 + 0.03681550508743799 * f64::abs(self.b_l[23]));
                input_sample_l += self.b_l[24]
                    * (0.1344589034372228 - 0.13713036462146147 * f64::abs(self.b_l[24]));
                input_sample_l += self.b_l[25]
                    * (0.1387286894508812 - 0.2240124237329819 * f64::abs(self.b_l[25]));
                input_sample_l += self.b_l[26]
                    * (0.1491565009743455 - 0.2671880498152637 * f64::abs(self.b_l[26]));
                input_sample_l += self.b_l[27]
                    * (0.12766643217091783 - 0.2774566479566043 * f64::abs(self.b_l[27]));
                input_sample_l += self.b_l[28]
                    * (0.03675849788393101 - 0.1833827817355068 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.06307306864232835 + 0.06089480869040766 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.14947389348962944 + 0.0464210305479848 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.25235266566401526 + 0.08423062596460507 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.3349634404867968 + 0.09808328256677995 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.36590030482175445 + 0.1062265088895818 * f64::abs(self.b_l[33]));
                input_sample_l -= self.b_l[34]
                    * (0.3501519701146437 + 0.08982043516016047 * f64::abs(self.b_l[34]));
                input_sample_l -= self.b_l[35]
                    * (0.2680843758566509 + 0.00735561860229533 * f64::abs(self.b_l[35]));
                input_sample_l -= self.b_l[36]
                    * (0.1162431854329122 - 0.07142484314510467 * f64::abs(self.b_l[36]));
                input_sample_l += self.b_l[37]
                    * (0.05617084165377551 + 0.11785854050350089 * f64::abs(self.b_l[37]));
                input_sample_l += self.b_l[38]
                    * (0.20540028692589385 + 0.20479174663329586 * f64::abs(self.b_l[38]));
                input_sample_l += self.b_l[39]
                    * (0.3045541500304382 + 0.2907486458009685 * f64::abs(self.b_l[39]));
                input_sample_l += self.b_l[40]
                    * (0.33810750937829476 + 0.291823079213168 * f64::abs(self.b_l[40]));
                input_sample_l += self.b_l[41]
                    * (0.3193613336527743 + 0.26535537727394987 * f64::abs(self.b_l[41]));
                input_sample_l += self.b_l[42]
                    * (0.27388548321981876 + 0.1973504999053835 * f64::abs(self.b_l[42]));
                input_sample_l += self.b_l[43]
                    * (0.21454597517994098 + 0.06415909270247236 * f64::abs(self.b_l[43]));
                input_sample_l += self.b_l[44]
                    * (0.15001045817707717 - 0.03831118543404573 * f64::abs(self.b_l[44]));
                input_sample_l += self.b_l[45]
                    * (0.07283437284653138 - 0.09281952429543777 * f64::abs(self.b_l[45]));
                input_sample_l -= self.b_l[46]
                    * (0.03917872184241358 + 0.1430629146139881 * f64::abs(self.b_l[46]));
                input_sample_l -= self.b_l[47]
                    * (0.16695932032148642 + 0.19138995946950504 * f64::abs(self.b_l[47]));
                input_sample_l -= self.b_l[48]
                    * (0.2705585446690946 + 0.22531296466343192 * f64::abs(self.b_l[48]));
                input_sample_l -= self.b_l[49]
                    * (0.3325635730757827 + 0.23305840475692102 * f64::abs(self.b_l[49]));
                input_sample_l -= self.b_l[50]
                    * (0.3345977011683444 + 0.2409182261891757 * f64::abs(self.b_l[50]));
                input_sample_l -= self.b_l[51]
                    * (0.2715668723633809 + 0.24062938573512443 * f64::abs(self.b_l[51]));
                input_sample_l -= self.b_l[52]
                    * (0.17197093288412094 + 0.1908308509199342 * f64::abs(self.b_l[52]));
                input_sample_l -= self.b_l[53]
                    * (0.06738628195910543 + 0.10268609751019808 * f64::abs(self.b_l[53]));
                input_sample_l += self.b_l[54]
                    * (0.0022242921820429 + 0.01439664435720548 * f64::abs(self.b_l[54]));
                input_sample_l += self.b_l[55]
                    * (0.01346992803494091 + 0.15947137113534526 * f64::abs(self.b_l[55]));
                input_sample_l -= self.b_l[56]
                    * (0.02038911881377448 - 0.2676317075241616 * f64::abs(self.b_l[56]));
                input_sample_l -= self.b_l[57]
                    * (0.08233579178189687 - 0.29415931086406055 * f64::abs(self.b_l[57]));
                input_sample_l -= self.b_l[58]
                    * (0.15447855089824883 - 0.2648918699084081 * f64::abs(self.b_l[58]));
                input_sample_l -= self.b_l[59]
                    * (0.20518281113362655 - 0.1613538225752286 * f64::abs(self.b_l[59]));
                input_sample_l -= self.b_l[60]
                    * (0.22244686050232007 + 0.00847180390247432 * f64::abs(self.b_l[60]));
                input_sample_l -= self.b_l[61]
                    * (0.21849243134998034 + 0.1446059524575374 * f64::abs(self.b_l[61]));
                input_sample_l -= self.b_l[62]
                    * (0.20256105734574054 + 0.18932793221831667 * f64::abs(self.b_l[62]));
                input_sample_l -= self.b_l[63]
                    * (0.186040700542954 + 0.17250665610927965 * f64::abs(self.b_l[63]));
                input_sample_l -= self.b_l[64]
                    * (0.1722284432205823 + 0.12992472027850357 * f64::abs(self.b_l[64]));
                input_sample_l -= self.b_l[65]
                    * (0.14447856616566443 + 0.09089219002147308 * f64::abs(self.b_l[65]));
                input_sample_l -= self.b_l[66]
                    * (0.10385520794251019 + 0.08600465834570559 * f64::abs(self.b_l[66]));
                input_sample_l -= self.b_l[67]
                    * (0.07124435678265063 + 0.09071532210549428 * f64::abs(self.b_l[67]));
                input_sample_l -= self.b_l[68]
                    * (0.05216857461197572 + 0.06794061706070262 * f64::abs(self.b_l[68]));
                input_sample_l -= self.b_l[69]
                    * (0.05235381920184123 + 0.02818101717909346 * f64::abs(self.b_l[69]));
                input_sample_l -= self.b_l[70]
                    * (0.07569701245553526 - 0.00634228544764946 * f64::abs(self.b_l[70]));
                input_sample_l -= self.b_l[71]
                    * (0.10320125382718826 - 0.02751486906644141 * f64::abs(self.b_l[71]));
                input_sample_l -= self.b_l[72]
                    * (0.12122120969079088 - 0.05434007312178933 * f64::abs(self.b_l[72]));
                input_sample_l -= self.b_l[73]
                    * (0.13438969117200902 - 0.09135218559713874 * f64::abs(self.b_l[73]));
                input_sample_l -= self.b_l[74]
                    * (0.1353439043752998 - 0.10437672041458675 * f64::abs(self.b_l[74]));
                input_sample_l -= self.b_l[75]
                    * (0.11424128854188388 - 0.08693450726462598 * f64::abs(self.b_l[75]));
                input_sample_l -= self.b_l[76]
                    * (0.08166894518596159 - 0.0694998943147512 * f64::abs(self.b_l[76]));
                input_sample_l -= self.b_l[77]
                    * (0.04293976378555305 - 0.05718625137421843 * f64::abs(self.b_l[77]));
                input_sample_l += self.b_l[78]
                    * (0.00933076320644409 + 0.01728285211520138 * f64::abs(self.b_l[78]));
                input_sample_l += self.b_l[79]
                    * (0.06450430362918153 - 0.02492994833691022 * f64::abs(self.b_l[79]));
                input_sample_l += self.b_l[80]
                    * (0.10187400687649277 - 0.03578455940532403 * f64::abs(self.b_l[80]));
                input_sample_l += self.b_l[81]
                    * (0.1103976329409457 - 0.03995523517573508 * f64::abs(self.b_l[81]));
                input_sample_l += self.b_l[82]
                    * (0.08557960776024547 - 0.03482514309492527 * f64::abs(self.b_l[82]));
                input_sample_l += self.b_l[83]
                    * (0.02730881850805332 - 0.00514750108411127 * f64::abs(self.b_l[83]));
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.044;
                dry_sample_l = ((input_sample_l * (1.0 - randy) + self.last_cab_sample_l * randy)
                    * wet
                    + dry_sample_l * (1.0 - wet))
                    * outputlevel;
                self.last_cab_sample_l = input_sample_l;
                input_sample_l = dry_sample_l;
                temp = (input_sample_r + self.smooth_cab_ar) / 3.0;
                self.smooth_cab_ar = input_sample_r;
                input_sample_r = temp;
                self.b_r[83] = self.b_r[82];
                self.b_r[82] = self.b_r[81];
                self.b_r[81] = self.b_r[80];
                self.b_r[80] = self.b_r[79];
                self.b_r[79] = self.b_r[78];
                self.b_r[78] = self.b_r[77];
                self.b_r[77] = self.b_r[76];
                self.b_r[76] = self.b_r[75];
                self.b_r[75] = self.b_r[74];
                self.b_r[74] = self.b_r[73];
                self.b_r[73] = self.b_r[72];
                self.b_r[72] = self.b_r[71];
                self.b_r[71] = self.b_r[70];
                self.b_r[70] = self.b_r[69];
                self.b_r[69] = self.b_r[68];
                self.b_r[68] = self.b_r[67];
                self.b_r[67] = self.b_r[66];
                self.b_r[66] = self.b_r[65];
                self.b_r[65] = self.b_r[64];
                self.b_r[64] = self.b_r[63];
                self.b_r[63] = self.b_r[62];
                self.b_r[62] = self.b_r[61];
                self.b_r[61] = self.b_r[60];
                self.b_r[60] = self.b_r[59];
                self.b_r[59] = self.b_r[58];
                self.b_r[58] = self.b_r[57];
                self.b_r[57] = self.b_r[56];
                self.b_r[56] = self.b_r[55];
                self.b_r[55] = self.b_r[54];
                self.b_r[54] = self.b_r[53];
                self.b_r[53] = self.b_r[52];
                self.b_r[52] = self.b_r[51];
                self.b_r[51] = self.b_r[50];
                self.b_r[50] = self.b_r[49];
                self.b_r[49] = self.b_r[48];
                self.b_r[48] = self.b_r[47];
                self.b_r[47] = self.b_r[46];
                self.b_r[46] = self.b_r[45];
                self.b_r[45] = self.b_r[44];
                self.b_r[44] = self.b_r[43];
                self.b_r[43] = self.b_r[42];
                self.b_r[42] = self.b_r[41];
                self.b_r[41] = self.b_r[40];
                self.b_r[40] = self.b_r[39];
                self.b_r[39] = self.b_r[38];
                self.b_r[38] = self.b_r[37];
                self.b_r[37] = self.b_r[36];
                self.b_r[36] = self.b_r[35];
                self.b_r[35] = self.b_r[34];
                self.b_r[34] = self.b_r[33];
                self.b_r[33] = self.b_r[32];
                self.b_r[32] = self.b_r[31];
                self.b_r[31] = self.b_r[30];
                self.b_r[30] = self.b_r[29];
                self.b_r[29] = self.b_r[28];
                self.b_r[28] = self.b_r[27];
                self.b_r[27] = self.b_r[26];
                self.b_r[26] = self.b_r[25];
                self.b_r[25] = self.b_r[24];
                self.b_r[24] = self.b_r[23];
                self.b_r[23] = self.b_r[22];
                self.b_r[22] = self.b_r[21];
                self.b_r[21] = self.b_r[20];
                self.b_r[20] = self.b_r[19];
                self.b_r[19] = self.b_r[18];
                self.b_r[18] = self.b_r[17];
                self.b_r[17] = self.b_r[16];
                self.b_r[16] = self.b_r[15];
                self.b_r[15] = self.b_r[14];
                self.b_r[14] = self.b_r[13];
                self.b_r[13] = self.b_r[12];
                self.b_r[12] = self.b_r[11];
                self.b_r[11] = self.b_r[10];
                self.b_r[10] = self.b_r[9];
                self.b_r[9] = self.b_r[8];
                self.b_r[8] = self.b_r[7];
                self.b_r[7] = self.b_r[6];
                self.b_r[6] = self.b_r[5];
                self.b_r[5] = self.b_r[4];
                self.b_r[4] = self.b_r[3];
                self.b_r[3] = self.b_r[2];
                self.b_r[2] = self.b_r[1];
                self.b_r[1] = self.b_r[0];
                self.b_r[0] = input_sample_r;
                input_sample_r += self.b_r[1]
                    * (1.2955048161047513 + 0.19713872057074355 * f64::abs(self.b_r[1]));
                input_sample_r += self.b_r[2]
                    * (1.4230256989546262 + 0.30599505521284787 * f64::abs(self.b_r[2]));
                input_sample_r += self.b_r[3]
                    * (1.2872819580419756 + 0.23168333460446133 * f64::abs(self.b_r[3]));
                input_sample_r += self.b_r[4]
                    * (0.8855378429082269 + 0.14263256172918892 * f64::abs(self.b_r[4]));
                input_sample_r +=
                    self.b_r[5] * (0.3712905491843232 + 0.0015004094420592 * f64::abs(self.b_r[5]));
                input_sample_r -=
                    self.b_r[6] * (0.1215095941255632 + 0.3277627362056911 * f64::abs(self.b_r[6]));
                input_sample_r -= self.b_r[7]
                    * (0.44900065463203775 + 0.7410121492529882 * f64::abs(self.b_r[7]));
                input_sample_r -=
                    self.b_r[8] * (0.5405878190818648 + 1.0782170745900839 * f64::abs(self.b_r[8]));
                input_sample_r -=
                    self.b_r[9] * (0.4936196640179139 + 1.235401090148505 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.39819495093078133 + 1.1124721373091775 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.3137927998543552 + 0.803303603596383 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.30744359242808555 + 0.42132528876858205 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.33943170284673974 + 0.09183418349389982 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.3383877511928639 - 0.06453051658561271 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.30682305697961665 - 0.09549380253249232 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.23408741339295336 - 0.08083404732361277 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.10411746814025019 + 0.0025365128124578 * f64::abs(self.b_r[17]));
                input_sample_r += self.b_r[18]
                    * (0.00133623776084696 - 0.0444726787086582 * f64::abs(self.b_r[18]));
                input_sample_r += self.b_r[19]
                    * (0.02461903992114161 + 0.0753067173265555 * f64::abs(self.b_r[19]));
                input_sample_r += self.b_r[20]
                    * (0.02086715842475373 + 0.227958602368049 * f64::abs(self.b_r[20]));
                input_sample_r += self.b_r[21]
                    * (0.02761433637100917 + 0.26108320417844094 * f64::abs(self.b_r[21]));
                input_sample_r += self.b_r[22]
                    * (0.04475285369162533 + 0.19160705011061663 * f64::abs(self.b_r[22]));
                input_sample_r += self.b_r[23]
                    * (0.09447338372862381 + 0.03681550508743799 * f64::abs(self.b_r[23]));
                input_sample_r += self.b_r[24]
                    * (0.1344589034372228 - 0.13713036462146147 * f64::abs(self.b_r[24]));
                input_sample_r += self.b_r[25]
                    * (0.1387286894508812 - 0.2240124237329819 * f64::abs(self.b_r[25]));
                input_sample_r += self.b_r[26]
                    * (0.1491565009743455 - 0.2671880498152637 * f64::abs(self.b_r[26]));
                input_sample_r += self.b_r[27]
                    * (0.12766643217091783 - 0.2774566479566043 * f64::abs(self.b_r[27]));
                input_sample_r += self.b_r[28]
                    * (0.03675849788393101 - 0.1833827817355068 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.06307306864232835 + 0.06089480869040766 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.14947389348962944 + 0.0464210305479848 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.25235266566401526 + 0.08423062596460507 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.3349634404867968 + 0.09808328256677995 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.36590030482175445 + 0.1062265088895818 * f64::abs(self.b_r[33]));
                input_sample_r -= self.b_r[34]
                    * (0.3501519701146437 + 0.08982043516016047 * f64::abs(self.b_r[34]));
                input_sample_r -= self.b_r[35]
                    * (0.2680843758566509 + 0.00735561860229533 * f64::abs(self.b_r[35]));
                input_sample_r -= self.b_r[36]
                    * (0.1162431854329122 - 0.07142484314510467 * f64::abs(self.b_r[36]));
                input_sample_r += self.b_r[37]
                    * (0.05617084165377551 + 0.11785854050350089 * f64::abs(self.b_r[37]));
                input_sample_r += self.b_r[38]
                    * (0.20540028692589385 + 0.20479174663329586 * f64::abs(self.b_r[38]));
                input_sample_r += self.b_r[39]
                    * (0.3045541500304382 + 0.2907486458009685 * f64::abs(self.b_r[39]));
                input_sample_r += self.b_r[40]
                    * (0.33810750937829476 + 0.291823079213168 * f64::abs(self.b_r[40]));
                input_sample_r += self.b_r[41]
                    * (0.3193613336527743 + 0.26535537727394987 * f64::abs(self.b_r[41]));
                input_sample_r += self.b_r[42]
                    * (0.27388548321981876 + 0.1973504999053835 * f64::abs(self.b_r[42]));
                input_sample_r += self.b_r[43]
                    * (0.21454597517994098 + 0.06415909270247236 * f64::abs(self.b_r[43]));
                input_sample_r += self.b_r[44]
                    * (0.15001045817707717 - 0.03831118543404573 * f64::abs(self.b_r[44]));
                input_sample_r += self.b_r[45]
                    * (0.07283437284653138 - 0.09281952429543777 * f64::abs(self.b_r[45]));
                input_sample_r -= self.b_r[46]
                    * (0.03917872184241358 + 0.1430629146139881 * f64::abs(self.b_r[46]));
                input_sample_r -= self.b_r[47]
                    * (0.16695932032148642 + 0.19138995946950504 * f64::abs(self.b_r[47]));
                input_sample_r -= self.b_r[48]
                    * (0.2705585446690946 + 0.22531296466343192 * f64::abs(self.b_r[48]));
                input_sample_r -= self.b_r[49]
                    * (0.3325635730757827 + 0.23305840475692102 * f64::abs(self.b_r[49]));
                input_sample_r -= self.b_r[50]
                    * (0.3345977011683444 + 0.2409182261891757 * f64::abs(self.b_r[50]));
                input_sample_r -= self.b_r[51]
                    * (0.2715668723633809 + 0.24062938573512443 * f64::abs(self.b_r[51]));
                input_sample_r -= self.b_r[52]
                    * (0.17197093288412094 + 0.1908308509199342 * f64::abs(self.b_r[52]));
                input_sample_r -= self.b_r[53]
                    * (0.06738628195910543 + 0.10268609751019808 * f64::abs(self.b_r[53]));
                input_sample_r += self.b_r[54]
                    * (0.0022242921820429 + 0.01439664435720548 * f64::abs(self.b_r[54]));
                input_sample_r += self.b_r[55]
                    * (0.01346992803494091 + 0.15947137113534526 * f64::abs(self.b_r[55]));
                input_sample_r -= self.b_r[56]
                    * (0.02038911881377448 - 0.2676317075241616 * f64::abs(self.b_r[56]));
                input_sample_r -= self.b_r[57]
                    * (0.08233579178189687 - 0.29415931086406055 * f64::abs(self.b_r[57]));
                input_sample_r -= self.b_r[58]
                    * (0.15447855089824883 - 0.2648918699084081 * f64::abs(self.b_r[58]));
                input_sample_r -= self.b_r[59]
                    * (0.20518281113362655 - 0.1613538225752286 * f64::abs(self.b_r[59]));
                input_sample_r -= self.b_r[60]
                    * (0.22244686050232007 + 0.00847180390247432 * f64::abs(self.b_r[60]));
                input_sample_r -= self.b_r[61]
                    * (0.21849243134998034 + 0.1446059524575374 * f64::abs(self.b_r[61]));
                input_sample_r -= self.b_r[62]
                    * (0.20256105734574054 + 0.18932793221831667 * f64::abs(self.b_r[62]));
                input_sample_r -= self.b_r[63]
                    * (0.186040700542954 + 0.17250665610927965 * f64::abs(self.b_r[63]));
                input_sample_r -= self.b_r[64]
                    * (0.1722284432205823 + 0.12992472027850357 * f64::abs(self.b_r[64]));
                input_sample_r -= self.b_r[65]
                    * (0.14447856616566443 + 0.09089219002147308 * f64::abs(self.b_r[65]));
                input_sample_r -= self.b_r[66]
                    * (0.10385520794251019 + 0.08600465834570559 * f64::abs(self.b_r[66]));
                input_sample_r -= self.b_r[67]
                    * (0.07124435678265063 + 0.09071532210549428 * f64::abs(self.b_r[67]));
                input_sample_r -= self.b_r[68]
                    * (0.05216857461197572 + 0.06794061706070262 * f64::abs(self.b_r[68]));
                input_sample_r -= self.b_r[69]
                    * (0.05235381920184123 + 0.02818101717909346 * f64::abs(self.b_r[69]));
                input_sample_r -= self.b_r[70]
                    * (0.07569701245553526 - 0.00634228544764946 * f64::abs(self.b_r[70]));
                input_sample_r -= self.b_r[71]
                    * (0.10320125382718826 - 0.02751486906644141 * f64::abs(self.b_r[71]));
                input_sample_r -= self.b_r[72]
                    * (0.12122120969079088 - 0.05434007312178933 * f64::abs(self.b_r[72]));
                input_sample_r -= self.b_r[73]
                    * (0.13438969117200902 - 0.09135218559713874 * f64::abs(self.b_r[73]));
                input_sample_r -= self.b_r[74]
                    * (0.1353439043752998 - 0.10437672041458675 * f64::abs(self.b_r[74]));
                input_sample_r -= self.b_r[75]
                    * (0.11424128854188388 - 0.08693450726462598 * f64::abs(self.b_r[75]));
                input_sample_r -= self.b_r[76]
                    * (0.08166894518596159 - 0.0694998943147512 * f64::abs(self.b_r[76]));
                input_sample_r -= self.b_r[77]
                    * (0.04293976378555305 - 0.05718625137421843 * f64::abs(self.b_r[77]));
                input_sample_r += self.b_r[78]
                    * (0.00933076320644409 + 0.01728285211520138 * f64::abs(self.b_r[78]));
                input_sample_r += self.b_r[79]
                    * (0.06450430362918153 - 0.02492994833691022 * f64::abs(self.b_r[79]));
                input_sample_r += self.b_r[80]
                    * (0.10187400687649277 - 0.03578455940532403 * f64::abs(self.b_r[80]));
                input_sample_r += self.b_r[81]
                    * (0.1103976329409457 - 0.03995523517573508 * f64::abs(self.b_r[81]));
                input_sample_r += self.b_r[82]
                    * (0.08557960776024547 - 0.03482514309492527 * f64::abs(self.b_r[82]));
                input_sample_r += self.b_r[83]
                    * (0.02730881850805332 - 0.00514750108411127 * f64::abs(self.b_r[83]));
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.04;
                dry_sample_r = ((input_sample_r * (1.0 - randy) + self.last_cab_sample_r * randy)
                    * wet
                    + dry_sample_r * (1.0 - wet))
                    * outputlevel;
                self.last_cab_sample_r = input_sample_r;
                input_sample_r = dry_sample_r;
                if cycle_end == 4 {
                    self.last_ref_l[0] = self.last_ref_l[4];
                    self.last_ref_l[2] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[1] = (self.last_ref_l[0] + self.last_ref_l[2]) / 2.0;
                    self.last_ref_l[3] = (self.last_ref_l[2] + input_sample_l) / 2.0;
                    self.last_ref_l[4] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[4];
                    self.last_ref_r[2] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[1] = (self.last_ref_r[0] + self.last_ref_r[2]) / 2.0;
                    self.last_ref_r[3] = (self.last_ref_r[2] + input_sample_r) / 2.0;
                    self.last_ref_r[4] = input_sample_r;
                }
                if cycle_end == 3 {
                    self.last_ref_l[0] = self.last_ref_l[3];
                    self.last_ref_l[2] =
                        (self.last_ref_l[0] + self.last_ref_l[0] + input_sample_l) / 3.0;
                    self.last_ref_l[1] =
                        (self.last_ref_l[0] + input_sample_l + input_sample_l) / 3.0;
                    self.last_ref_l[3] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[3];
                    self.last_ref_r[2] =
                        (self.last_ref_r[0] + self.last_ref_r[0] + input_sample_r) / 3.0;
                    self.last_ref_r[1] =
                        (self.last_ref_r[0] + input_sample_r + input_sample_r) / 3.0;
                    self.last_ref_r[3] = input_sample_r;
                }
                if cycle_end == 2 {
                    self.last_ref_l[0] = self.last_ref_l[2];
                    self.last_ref_l[1] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[2] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[2];
                    self.last_ref_r[1] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[2] = input_sample_r;
                }
                if cycle_end == 1 {
                    self.last_ref_l[0] = input_sample_l;
                    self.last_ref_r[0] = input_sample_r;
                }
                self.cycle = 0;
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            } else {
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            }
            {
                let selector = cycle_end;
                let mut active = false;
                active |= selector == 4;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[7]) * 0.5;
                    self.last_ref_l[7] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[7]) * 0.5;
                    self.last_ref_r[7] = self.last_ref_r[8];
                }
                active |= selector == 3;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[6]) * 0.5;
                    self.last_ref_l[6] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[6]) * 0.5;
                    self.last_ref_r[6] = self.last_ref_r[8];
                }
                active |= selector == 2;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[5]) * 0.5;
                    self.last_ref_l[5] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[5]) * 0.5;
                    self.last_ref_r[5] = self.last_ref_r[8];
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
