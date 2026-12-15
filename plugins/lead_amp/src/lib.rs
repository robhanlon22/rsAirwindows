//! LeadAmp · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::convolution::{History, cabinets};
use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, biquad, buffer, math, noise, resample,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "LeadAmp",
    "rsleda",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Tone", 0.5),
        Parameter::new("Output", 0.8),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    store_sample_l: f64,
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
    iir_lowpass_l: f64,
    iir_spk_al: f64,
    iir_spk_bl: f64,
    iir_sub_l: f64,
    odd_l: Box<[f64]>,
    even_l: Box<[f64]>,
    store_sample_r: f64,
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
    iir_lowpass_r: f64,
    iir_spk_ar: f64,
    iir_spk_br: f64,
    iir_sub_r: f64,
    odd_r: Box<[f64]>,
    even_r: Box<[f64]>,
    flip: bool,
    count: i32,
    cabinet_l: History<{ cabinets::BOUTIQUE.len() }>,
    last_cab_sample_l: f64,
    smooth_cab_al: f64,
    smooth_cab_bl: f64,
    cabinet_r: History<{ cabinets::BOUTIQUE.len() }>,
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
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            store_sample_l: 0.0,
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
            iir_lowpass_l: 0.0,
            iir_spk_al: 0.0,
            iir_spk_bl: 0.0,
            iir_sub_l: 0.0,
            odd_l: buffer(old.as_deref_mut().map(|s| &mut s.odd_l), 0.0, 257),
            even_l: buffer(old.as_deref_mut().map(|s| &mut s.even_l), 0.0, 257),
            store_sample_r: 0.0,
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
            iir_lowpass_r: 0.0,
            iir_spk_ar: 0.0,
            iir_spk_br: 0.0,
            iir_sub_r: 0.0,
            odd_r: buffer(old.as_deref_mut().map(|s| &mut s.odd_r), 0.0, 257),
            even_r: buffer(old.map(|s| &mut s.even_r), 0.0, 257),
            flip: false,
            count: 0,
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
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_tone, control_output, control_dry_wet] = params;
        let bassfill = f64::from(control_gain);
        let startlevel: f64 = bassfill;
        let samplerate: f64 = sample_rate;
        let basstrim: f64 = bassfill / 10.0;
        let tone_eq = f64::from(control_tone) / samplerate * 22050.0;
        let eq: f64 = basstrim / samplerate * 22050.0;
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let overallscale = math::scale(sample_rate);
        self.interpolation.configure(overallscale);
        let bleed: f64 = outputlevel / 16.0;
        let bassfactor: f64 = 1.0 - basstrim * basstrim;
        let beq: f64 = bleed / samplerate * 22050.0;
        let mut diagonal: i32 = (0.000861678 * samplerate) as i32;
        if diagonal > 127 {
            diagonal = 127;
        }
        let side: i32 = (f64::from(diagonal) / 1.4142135623730951) as i32;
        let down: i32 = (side + diagonal) / 2;
        let mut cutoff: f64 = (15000.0 + f64::from(control_tone) * 10000.0) / sample_rate;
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
            let mut basscut_l: f64 = 0.99;
            let mut inputlevel_l: f64 = startlevel;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_al = self.iir_sample_al * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_al * basscut_l;
            let mut bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            bridgerectifier = self.smooth_al + input_sample_l;
            self.smooth_al = input_sample_l;
            input_sample_l = bridgerectifier;
            let mut basscut_r: f64 = 0.99;
            let mut inputlevel_r: f64 = startlevel;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_ar = self.iir_sample_ar * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_ar * basscut_r;
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            bridgerectifier = self.smooth_ar + input_sample_r;
            self.smooth_ar = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_bl = self.iir_sample_bl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_bl * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_bl + input_sample_l;
            self.smooth_bl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_br = self.iir_sample_br * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_br * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_br + input_sample_r;
            self.smooth_br = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_c.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_c.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_cl = self.iir_sample_cl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_cl * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_cl + input_sample_l;
            self.smooth_cl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_cr = self.iir_sample_cr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_cr * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_cr + input_sample_r;
            self.smooth_cr = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_dl = self.iir_sample_dl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_dl * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_dl + input_sample_l;
            self.smooth_dl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_dr = self.iir_sample_dr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_dr * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_dr + input_sample_r;
            self.smooth_dr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_el = self.iir_sample_el * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_el * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_el + input_sample_l;
            self.smooth_el = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_er = self.iir_sample_er * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_er * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_er + input_sample_r;
            self.smooth_er = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_fl = self.iir_sample_fl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_fl * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_fl + input_sample_l;
            self.smooth_fl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_fr = self.iir_sample_fr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_fr * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_fr + input_sample_r;
            self.smooth_fr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_gl = self.iir_sample_gl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_gl * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_gl + input_sample_l;
            self.smooth_gl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_gr = self.iir_sample_gr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_gr * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_gr + input_sample_r;
            self.smooth_gr = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_hl = self.iir_sample_hl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_hl * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_hl + input_sample_l;
            self.smooth_hl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_hr = self.iir_sample_hr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_hr * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_hr + input_sample_r;
            self.smooth_hr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_f.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_f.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_il = self.iir_sample_il * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_il * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_il + input_sample_l;
            self.smooth_il = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_ir = self.iir_sample_ir * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_ir * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_ir + input_sample_r;
            self.smooth_ir = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_jl = self.iir_sample_jl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_jl * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_jl + input_sample_l;
            self.smooth_jl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_jr = self.iir_sample_jr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_jr * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_jr + input_sample_r;
            self.smooth_jr = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_l *= inputlevel_l;

            self.iir_sample_kl = self.iir_sample_kl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_kl * basscut_l;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            bridgerectifier = self.smooth_kl + input_sample_l;
            self.smooth_kl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;

            self.iir_sample_kr = self.iir_sample_kr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_kr * basscut_r;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            bridgerectifier = self.smooth_kr + input_sample_r;
            self.smooth_kr = input_sample_r;
            input_sample_r = bridgerectifier;
            self.iir_lowpass_l = self.iir_lowpass_l * (1.0 - tone_eq) + input_sample_l * tone_eq;
            input_sample_l = self.iir_lowpass_l;
            self.iir_lowpass_r = self.iir_lowpass_r * (1.0 - tone_eq) + input_sample_r * tone_eq;
            input_sample_r = self.iir_lowpass_r;
            self.iir_spk_al = self.iir_spk_al * (1.0 - beq) + input_sample_l * beq;
            self.iir_spk_ar = self.iir_spk_ar * (1.0 - beq) + input_sample_r * beq;
            if self.count < 0 || self.count > 128 {
                self.count = 128;
            }
            let result_bl: f64;
            let result_br: f64;
            if self.flip {
                self.odd_l[(self.count + 128) as usize] = {
                    self.odd_l[self.count as usize] = self.iir_spk_al;
                    self.odd_l[self.count as usize]
                };
                result_bl = self.odd_l[(self.count + down) as usize]
                    + self.odd_l[(self.count + side) as usize]
                    + self.odd_l[(self.count + diagonal) as usize];
                self.odd_r[(self.count + 128) as usize] = {
                    self.odd_r[self.count as usize] = self.iir_spk_ar;
                    self.odd_r[self.count as usize]
                };
                result_br = self.odd_r[(self.count + down) as usize]
                    + self.odd_r[(self.count + side) as usize]
                    + self.odd_r[(self.count + diagonal) as usize];
            } else {
                self.even_l[(self.count + 128) as usize] = {
                    self.even_l[self.count as usize] = self.iir_spk_al;
                    self.even_l[self.count as usize]
                };
                result_bl = self.even_l[(self.count + down) as usize]
                    + self.even_l[(self.count + side) as usize]
                    + self.even_l[(self.count + diagonal) as usize];
                self.even_r[(self.count + 128) as usize] = {
                    self.even_r[self.count as usize] = self.iir_spk_ar;
                    self.even_r[self.count as usize]
                };
                result_br = self.even_r[(self.count + down) as usize]
                    + self.even_r[(self.count + side) as usize]
                    + self.even_r[(self.count + diagonal) as usize];
            }
            self.count -= 1;
            self.iir_spk_bl = self.iir_spk_bl * (1.0 - beq) + result_bl * beq;
            input_sample_l += self.iir_spk_bl * bleed;
            self.iir_spk_br = self.iir_spk_br * (1.0 - beq) + result_br * beq;
            input_sample_r += self.iir_spk_br * bleed;
            self.iir_sub_l = self.iir_sub_l * (1.0 - beq) + input_sample_l * beq;
            input_sample_l += self.iir_sub_l * bassfill;
            self.iir_sub_r = self.iir_sub_r * (1.0 - beq) + input_sample_r * beq;
            input_sample_r += self.iir_sub_r * bassfill;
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
            let mut randy: f64 = f64::from(self.noise.left) / noise::UINT_MAX * 0.084;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / noise::UINT_MAX * 0.084;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.store_sample_r * randy) * outputlevel;
            self.store_sample_r = input_sample_r;
            self.flip = !self.flip;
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
                    .color(input_sample_l, 1.0, cabinets::BOUTIQUE);
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                randy = f64::from(self.noise.left) / noise::UINT_MAX * 0.079;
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
                    .color(input_sample_r, 1.0, cabinets::BOUTIQUE);
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                randy = f64::from(self.noise.right) / noise::UINT_MAX * 0.079;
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
