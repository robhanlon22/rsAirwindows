//! GrindAmp · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::convolution::{History, cabinets};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, math, noise, resample};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
    cabinet_l: History<{ cabinets::HP_STACK.len() }>,
    last_cab_sample_l: f64,
    smooth_cab_al: f64,
    smooth_cab_bl: f64,
    cabinet_r: History<{ cabinets::HP_STACK.len() }>,
    last_cab_sample_r: f64,
    smooth_cab_ar: f64,
    smooth_cab_br: f64,
    smooth_l: [f64; 3],
    smooth_r: [f64; 3],
    interpolation: resample::Interpolator,
    fix_a: biquad::Stereo,
    fix_b: biquad::Stereo,
    fix_c: biquad::Stereo,
    fix_d: biquad::Stereo,
    fix_e: biquad::Stereo,
    fix_f: biquad::Stereo,
    noise: noise::Stereo,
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
            cabinet_l: History::default(),
            last_cab_sample_l: 0.0,
            smooth_cab_al: 0.0,
            smooth_cab_bl: 0.0,
            cabinet_r: History::default(),
            last_cab_sample_r: 0.0,
            smooth_cab_ar: 0.0,
            smooth_cab_br: 0.0,
            smooth_l: [0.0; 3],
            smooth_r: [0.0; 3],
            interpolation: resample::Interpolator::default(),
            fix_a: Default::default(),
            fix_b: Default::default(),
            fix_c: Default::default(),
            fix_d: Default::default(),
            fix_e: Default::default(),
            fix_f: Default::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_tone, control_output, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        self.interpolation.configure(overallscale);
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
            let mut randy: f64 = f64::from(self.noise.left) / noise::UINT_MAX * 0.061;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / noise::UINT_MAX * 0.061;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.store_sample_r * randy) * outputlevel;
            self.store_sample_r = input_sample_r;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            if self.interpolation.advance() {
                let mut temp: f64 = (input_sample_l + self.smooth_cab_al) / 3.0;
                self.smooth_cab_al = input_sample_l;
                input_sample_l = temp;
                input_sample_l = self
                    .cabinet_l
                    .color(input_sample_l, 1.0, cabinets::HP_STACK);
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                randy = f64::from(self.noise.left) / noise::UINT_MAX * 0.044;
                dry_sample_l = ((input_sample_l * (1.0 - randy) + self.last_cab_sample_l * randy)
                    * wet
                    + dry_sample_l * (1.0 - wet))
                    * outputlevel;
                self.last_cab_sample_l = input_sample_l;
                input_sample_l = dry_sample_l;
                temp = (input_sample_r + self.smooth_cab_ar) / 3.0;
                self.smooth_cab_ar = input_sample_r;
                input_sample_r = temp;
                input_sample_r = self
                    .cabinet_r
                    .color(input_sample_r, 1.0, cabinets::HP_STACK);
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                randy = f64::from(self.noise.right) / noise::UINT_MAX * 0.04;
                dry_sample_r = ((input_sample_r * (1.0 - randy) + self.last_cab_sample_r * randy)
                    * wet
                    + dry_sample_r * (1.0 - wet))
                    * outputlevel;
                self.last_cab_sample_r = input_sample_r;
                input_sample_r = dry_sample_r;
                self.interpolation.push([input_sample_l, input_sample_r]);
            }
            [input_sample_l, input_sample_r] = self.interpolation.frame();
            input_sample_l = self
                .interpolation
                .smooth(input_sample_l, &mut self.smooth_l);
            input_sample_r = self
                .interpolation
                .smooth(input_sample_r, &mut self.smooth_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
