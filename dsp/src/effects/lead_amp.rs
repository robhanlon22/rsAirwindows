//! LeadAmp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
            odd_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.odd_l), 0.0, 257),
            even_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.even_l), 0.0, 257),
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
            odd_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.odd_r), 0.0, 257),
            even_r: crate::buffer(old.map(|s| &mut s.even_r), 0.0, 257),
            flip: false,
            count: 0,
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
        let &[control_gain, control_tone, control_output, control_dry_wet] = params;
        let bassfill = f64::from(control_gain);
        let startlevel: f64 = bassfill;
        let samplerate: f64 = sample_rate;
        let basstrim: f64 = bassfill / 10.0;
        let tone_eq = f64::from(control_tone) / samplerate * 22050.0;
        let eq: f64 = basstrim / samplerate * 22050.0;
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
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
            let mut randy: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.084;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.084;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.store_sample_r * randy) * outputlevel;
            self.store_sample_r = input_sample_r;
            self.flip = !self.flip;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.cycle += 1;
            if self.cycle == cycle_end {
                let mut temp: f64 = (input_sample_l + self.smooth_cab_al) / 3.0;
                self.smooth_cab_al = input_sample_l;
                input_sample_l = temp;
                self.b_l[85] = self.b_l[84];
                self.b_l[84] = self.b_l[83];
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
                    * (1.3040658477616744 - 0.01410622186823351 * f64::abs(self.b_l[1]));
                input_sample_l += self.b_l[2]
                    * (1.0935097415437356 + 0.34478044709202327 * f64::abs(self.b_l[2]));
                input_sample_l +=
                    self.b_l[3] * (0.5228551005993826 + 0.8422584283736357 * f64::abs(self.b_l[3]));
                input_sample_l -= self.b_l[4]
                    * (0.00018126260714707 - 1.0244653798905812 * f64::abs(self.b_l[4]));
                input_sample_l -= self.b_l[5]
                    * (0.34943699771860115 - 0.8409470956779002 * f64::abs(self.b_l[5]));
                input_sample_l -= self.b_l[6]
                    * (0.5306804840793728 - 0.49231169327705593 * f64::abs(self.b_l[6]));
                input_sample_l -=
                    self.b_l[7] * (0.486316694067924 - 0.0896511176622361 * f64::abs(self.b_l[7]));
                input_sample_l -= self.b_l[8]
                    * (0.2809920194701413 + 0.23921137841068607 * f64::abs(self.b_l[8]));
                input_sample_l -= self.b_l[9]
                    * (0.10333290012666248 + 0.3505896268732148 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.06605032198166226 + 0.23447405567823365 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.1048580866126173 + 0.05025985449763527 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.1323119097301491 - 0.05484648240248013 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.12926184767180304 - 0.04054223744746116 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.1380269673983946 + 0.01876754906568237 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.16548980700926913 + 0.0677213075877117 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.14469310965751475 + 0.1059092884097878 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.0783845739609331 + 0.13120101199677947 * f64::abs(self.b_l[17]));
                input_sample_l -= self.b_l[18]
                    * (0.05123031606187391 + 0.13883400806512292 * f64::abs(self.b_l[18]));
                input_sample_l -= self.b_l[19]
                    * (0.0890610348193985 + 0.07840461228402337 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.1393926552262524 + 0.01194366471800457 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.14957600717294034 + 0.07687598594361914 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.1411270865404709 + 0.20118461131186977 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.14961020766492997 + 0.30005716443826147 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.1613038222465227 + 0.40459872030013055 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.15679868471080052 + 0.47292767226083465 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.16456530552807727 + 0.4518212147166648 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.16852385701909278 + 0.38272684270752266 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.1331756276096685 + 0.2882958027367077 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.09396196532150952 + 0.18886898332071317 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.10133496956734221 + 0.11158788414137354 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.16097596389376778 + 0.02621299102374547 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.21419006394821866 - 0.03585678078834797 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.21273234570555244 - 0.02574469802924526 * f64::abs(self.b_l[33]));
                input_sample_l -= self.b_l[34]
                    * (0.1693494879870783 + 0.01354331184333835 * f64::abs(self.b_l[34]));
                input_sample_l -= self.b_l[35]
                    * (0.11970436472852493 + 0.04242183865883427 * f64::abs(self.b_l[35]));
                input_sample_l -= self.b_l[36]
                    * (0.09329023656747724 + 0.06890873292358397 * f64::abs(self.b_l[36]));
                input_sample_l -= self.b_l[37]
                    * (0.10255328436608116 + 0.11482972519137427 * f64::abs(self.b_l[37]));
                input_sample_l -= self.b_l[38]
                    * (0.1388322335279681 + 0.1801601443143884 * f64::abs(self.b_l[38]));
                input_sample_l -= self.b_l[39]
                    * (0.16532844286979087 + 0.24521957638633446 * f64::abs(self.b_l[39]));
                input_sample_l -= self.b_l[40]
                    * (0.16254607738965438 + 0.2566947209757248 * f64::abs(self.b_l[40]));
                input_sample_l -= self.b_l[41]
                    * (0.15353207135544752 + 0.1504806468291273 * f64::abs(self.b_l[41]));
                input_sample_l -= self.b_l[42]
                    * (0.13039046390746015 - 0.00200335414623601 * f64::abs(self.b_l[42]));
                input_sample_l -= self.b_l[43]
                    * (0.06707245032180627 - 0.06498125592578702 * f64::abs(self.b_l[43]));
                input_sample_l += self.b_l[44]
                    * (0.01427326441869788 + 0.01940451360783622 * f64::abs(self.b_l[44]));
                input_sample_l += self.b_l[45]
                    * (0.06151238306578224 - 0.07335755969763329 * f64::abs(self.b_l[45]));
                input_sample_l += self.b_l[46]
                    * (0.04685840498892526 - 0.14258849371688248 * f64::abs(self.b_l[46]));
                input_sample_l -= self.b_l[47]
                    * (0.00950136304466093 + 0.1437935470766513 * f64::abs(self.b_l[47]));
                input_sample_l -= self.b_l[48]
                    * (0.06245771575493557 + 0.0763971858634611 * f64::abs(self.b_l[48]));
                input_sample_l -= self.b_l[49]
                    * (0.07159593175777741 - 0.00595536565276915 * f64::abs(self.b_l[49]));
                input_sample_l -= self.b_l[50]
                    * (0.03167929390245019 - 0.03856769526301793 * f64::abs(self.b_l[50]));
                input_sample_l += self.b_l[51]
                    * (0.01890898565110766 + 0.00760539424271147 * f64::abs(self.b_l[51]));
                input_sample_l += self.b_l[52]
                    * (0.0492616113783224 - 0.0641101443005339 * f64::abs(self.b_l[52]));
                input_sample_l += self.b_l[53]
                    * (0.05768814623421683 - 0.15068618173358578 * f64::abs(self.b_l[53]));
                input_sample_l += self.b_l[54]
                    * (0.06144258297076708 - 0.212006363291203 * f64::abs(self.b_l[54]));
                input_sample_l += self.b_l[55]
                    * (0.06348341960185613 - 0.19620269813094307 * f64::abs(self.b_l[55]));
                input_sample_l += self.b_l[56]
                    * (0.04877736350310589 - 0.11864999881200111 * f64::abs(self.b_l[56]));
                input_sample_l += self.b_l[57]
                    * (0.01010950997574472 - 0.02630070679113791 * f64::abs(self.b_l[57]));
                input_sample_l -= self.b_l[58]
                    * (0.02929178864801191 - 0.04439260202207482 * f64::abs(self.b_l[58]));
                input_sample_l -= self.b_l[59]
                    * (0.03484517126321562 - 0.04508635396034735 * f64::abs(self.b_l[59]));
                input_sample_l -= self.b_l[60]
                    * (0.0054717678043761 - 0.00205637806941426 * f64::abs(self.b_l[60]));
                input_sample_l += self.b_l[61]
                    * (0.02278296865283977 - 0.00063732526427685 * f64::abs(self.b_l[61]));
                input_sample_l += self.b_l[62]
                    * (0.02688982591366477 + 0.05333738901586284 * f64::abs(self.b_l[62]));
                input_sample_l += self.b_l[63]
                    * (0.01942012754957055 + 0.10942832669749143 * f64::abs(self.b_l[63]));
                input_sample_l += self.b_l[64]
                    * (0.01572585258756565 + 0.11189204189054594 * f64::abs(self.b_l[64]));
                input_sample_l += self.b_l[65]
                    * (0.01490550715016034 + 0.04449822818925343 * f64::abs(self.b_l[65]));
                input_sample_l += self.b_l[66]
                    * (0.01715683226376727 - 0.06944648050933899 * f64::abs(self.b_l[66]));
                input_sample_l += self.b_l[67]
                    * (0.02822659878011318 - 0.1784365216013282 * f64::abs(self.b_l[67]));
                input_sample_l += self.b_l[68]
                    * (0.03758307610456144 - 0.21986013433664692 * f64::abs(self.b_l[68]));
                input_sample_l += self.b_l[69]
                    * (0.03275008021608433 - 0.1586987867611217 * f64::abs(self.b_l[69]));
                input_sample_l += self.b_l[70]
                    * (0.01855749786752354 - 0.02337224995718105 * f64::abs(self.b_l[70]));
                input_sample_l += self.b_l[71]
                    * (0.00217095395782931 + 0.10971764224593601 * f64::abs(self.b_l[71]));
                input_sample_l -= self.b_l[72]
                    * (0.01851381451105007 - 0.17214910008793413 * f64::abs(self.b_l[72]));
                input_sample_l -= self.b_l[73]
                    * (0.04722574936345419 - 0.14341588977845254 * f64::abs(self.b_l[73]));
                input_sample_l -= self.b_l[74]
                    * (0.07151540514482006 - 0.04684695724814321 * f64::abs(self.b_l[74]));
                input_sample_l -= self.b_l[75]
                    * (0.06827195484995092 + 0.07022207121861397 * f64::abs(self.b_l[75]));
                input_sample_l -= self.b_l[76]
                    * (0.03290227240464227 + 0.16328400808152735 * f64::abs(self.b_l[76]));
                input_sample_l += self.b_l[77]
                    * (0.01043861198275382 - 0.2018448612607628 * f64::abs(self.b_l[77]));
                input_sample_l += self.b_l[78]
                    * (0.03236563559476477 - 0.1712582130638092 * f64::abs(self.b_l[78]));
                input_sample_l += self.b_l[79]
                    * (0.02040121529932702 - 0.09103660189829657 * f64::abs(self.b_l[79]));
                input_sample_l -= self.b_l[80]
                    * (0.00509649513318102 + 0.01170360991547489 * f64::abs(self.b_l[80]));
                input_sample_l -= self.b_l[81]
                    * (0.01388353426600228 - 0.03588955538451771 * f64::abs(self.b_l[81]));
                input_sample_l -= self.b_l[82]
                    * (0.00523671715033842 - 0.07068798057534148 * f64::abs(self.b_l[82]));
                input_sample_l += self.b_l[83]
                    * (0.00665852487721137 + 0.11666210640054926 * f64::abs(self.b_l[83]));
                input_sample_l += self.b_l[84]
                    * (0.0159354083293929 + 0.15844892856402149 * f64::abs(self.b_l[84]));
                input_sample_l += self.b_l[85]
                    * (0.02080509201836796 + 0.1718627442006585 * f64::abs(self.b_l[85]));
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.079;
                dry_sample_l = ((input_sample_l * (1.0 - randy) + self.last_cab_sample_l * randy)
                    * wet
                    + dry_sample_l * (1.0 - wet))
                    * outputlevel;
                self.last_cab_sample_l = input_sample_l;
                input_sample_l = dry_sample_l;
                temp = (input_sample_r + self.smooth_cab_ar) / 3.0;
                self.smooth_cab_ar = input_sample_r;
                input_sample_r = temp;
                self.b_r[85] = self.b_r[84];
                self.b_r[84] = self.b_r[83];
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
                    * (1.3040658477616744 - 0.01410622186823351 * f64::abs(self.b_r[1]));
                input_sample_r += self.b_r[2]
                    * (1.0935097415437356 + 0.34478044709202327 * f64::abs(self.b_r[2]));
                input_sample_r +=
                    self.b_r[3] * (0.5228551005993826 + 0.8422584283736357 * f64::abs(self.b_r[3]));
                input_sample_r -= self.b_r[4]
                    * (0.00018126260714707 - 1.0244653798905812 * f64::abs(self.b_r[4]));
                input_sample_r -= self.b_r[5]
                    * (0.34943699771860115 - 0.8409470956779002 * f64::abs(self.b_r[5]));
                input_sample_r -= self.b_r[6]
                    * (0.5306804840793728 - 0.49231169327705593 * f64::abs(self.b_r[6]));
                input_sample_r -=
                    self.b_r[7] * (0.486316694067924 - 0.0896511176622361 * f64::abs(self.b_r[7]));
                input_sample_r -= self.b_r[8]
                    * (0.2809920194701413 + 0.23921137841068607 * f64::abs(self.b_r[8]));
                input_sample_r -= self.b_r[9]
                    * (0.10333290012666248 + 0.3505896268732148 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.06605032198166226 + 0.23447405567823365 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.1048580866126173 + 0.05025985449763527 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.1323119097301491 - 0.05484648240248013 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.12926184767180304 - 0.04054223744746116 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.1380269673983946 + 0.01876754906568237 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.16548980700926913 + 0.0677213075877117 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.14469310965751475 + 0.1059092884097878 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.0783845739609331 + 0.13120101199677947 * f64::abs(self.b_r[17]));
                input_sample_r -= self.b_r[18]
                    * (0.05123031606187391 + 0.13883400806512292 * f64::abs(self.b_r[18]));
                input_sample_r -= self.b_r[19]
                    * (0.0890610348193985 + 0.07840461228402337 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.1393926552262524 + 0.01194366471800457 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.14957600717294034 + 0.07687598594361914 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.1411270865404709 + 0.20118461131186977 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.14961020766492997 + 0.30005716443826147 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.1613038222465227 + 0.40459872030013055 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.15679868471080052 + 0.47292767226083465 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.16456530552807727 + 0.4518212147166648 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.16852385701909278 + 0.38272684270752266 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.1331756276096685 + 0.2882958027367077 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.09396196532150952 + 0.18886898332071317 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.10133496956734221 + 0.11158788414137354 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.16097596389376778 + 0.02621299102374547 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.21419006394821866 - 0.03585678078834797 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.21273234570555244 - 0.02574469802924526 * f64::abs(self.b_r[33]));
                input_sample_r -= self.b_r[34]
                    * (0.1693494879870783 + 0.01354331184333835 * f64::abs(self.b_r[34]));
                input_sample_r -= self.b_r[35]
                    * (0.11970436472852493 + 0.04242183865883427 * f64::abs(self.b_r[35]));
                input_sample_r -= self.b_r[36]
                    * (0.09329023656747724 + 0.06890873292358397 * f64::abs(self.b_r[36]));
                input_sample_r -= self.b_r[37]
                    * (0.10255328436608116 + 0.11482972519137427 * f64::abs(self.b_r[37]));
                input_sample_r -= self.b_r[38]
                    * (0.1388322335279681 + 0.1801601443143884 * f64::abs(self.b_r[38]));
                input_sample_r -= self.b_r[39]
                    * (0.16532844286979087 + 0.24521957638633446 * f64::abs(self.b_r[39]));
                input_sample_r -= self.b_r[40]
                    * (0.16254607738965438 + 0.2566947209757248 * f64::abs(self.b_r[40]));
                input_sample_r -= self.b_r[41]
                    * (0.15353207135544752 + 0.1504806468291273 * f64::abs(self.b_r[41]));
                input_sample_r -= self.b_r[42]
                    * (0.13039046390746015 - 0.00200335414623601 * f64::abs(self.b_r[42]));
                input_sample_r -= self.b_r[43]
                    * (0.06707245032180627 - 0.06498125592578702 * f64::abs(self.b_r[43]));
                input_sample_r += self.b_r[44]
                    * (0.01427326441869788 + 0.01940451360783622 * f64::abs(self.b_r[44]));
                input_sample_r += self.b_r[45]
                    * (0.06151238306578224 - 0.07335755969763329 * f64::abs(self.b_r[45]));
                input_sample_r += self.b_r[46]
                    * (0.04685840498892526 - 0.14258849371688248 * f64::abs(self.b_r[46]));
                input_sample_r -= self.b_r[47]
                    * (0.00950136304466093 + 0.1437935470766513 * f64::abs(self.b_r[47]));
                input_sample_r -= self.b_r[48]
                    * (0.06245771575493557 + 0.0763971858634611 * f64::abs(self.b_r[48]));
                input_sample_r -= self.b_r[49]
                    * (0.07159593175777741 - 0.00595536565276915 * f64::abs(self.b_r[49]));
                input_sample_r -= self.b_r[50]
                    * (0.03167929390245019 - 0.03856769526301793 * f64::abs(self.b_r[50]));
                input_sample_r += self.b_r[51]
                    * (0.01890898565110766 + 0.00760539424271147 * f64::abs(self.b_r[51]));
                input_sample_r += self.b_r[52]
                    * (0.0492616113783224 - 0.0641101443005339 * f64::abs(self.b_r[52]));
                input_sample_r += self.b_r[53]
                    * (0.05768814623421683 - 0.15068618173358578 * f64::abs(self.b_r[53]));
                input_sample_r += self.b_r[54]
                    * (0.06144258297076708 - 0.212006363291203 * f64::abs(self.b_r[54]));
                input_sample_r += self.b_r[55]
                    * (0.06348341960185613 - 0.19620269813094307 * f64::abs(self.b_r[55]));
                input_sample_r += self.b_r[56]
                    * (0.04877736350310589 - 0.11864999881200111 * f64::abs(self.b_r[56]));
                input_sample_r += self.b_r[57]
                    * (0.01010950997574472 - 0.02630070679113791 * f64::abs(self.b_r[57]));
                input_sample_r -= self.b_r[58]
                    * (0.02929178864801191 - 0.04439260202207482 * f64::abs(self.b_r[58]));
                input_sample_r -= self.b_r[59]
                    * (0.03484517126321562 - 0.04508635396034735 * f64::abs(self.b_r[59]));
                input_sample_r -= self.b_r[60]
                    * (0.0054717678043761 - 0.00205637806941426 * f64::abs(self.b_r[60]));
                input_sample_r += self.b_r[61]
                    * (0.02278296865283977 - 0.00063732526427685 * f64::abs(self.b_r[61]));
                input_sample_r += self.b_r[62]
                    * (0.02688982591366477 + 0.05333738901586284 * f64::abs(self.b_r[62]));
                input_sample_r += self.b_r[63]
                    * (0.01942012754957055 + 0.10942832669749143 * f64::abs(self.b_r[63]));
                input_sample_r += self.b_r[64]
                    * (0.01572585258756565 + 0.11189204189054594 * f64::abs(self.b_r[64]));
                input_sample_r += self.b_r[65]
                    * (0.01490550715016034 + 0.04449822818925343 * f64::abs(self.b_r[65]));
                input_sample_r += self.b_r[66]
                    * (0.01715683226376727 - 0.06944648050933899 * f64::abs(self.b_r[66]));
                input_sample_r += self.b_r[67]
                    * (0.02822659878011318 - 0.1784365216013282 * f64::abs(self.b_r[67]));
                input_sample_r += self.b_r[68]
                    * (0.03758307610456144 - 0.21986013433664692 * f64::abs(self.b_r[68]));
                input_sample_r += self.b_r[69]
                    * (0.03275008021608433 - 0.1586987867611217 * f64::abs(self.b_r[69]));
                input_sample_r += self.b_r[70]
                    * (0.01855749786752354 - 0.02337224995718105 * f64::abs(self.b_r[70]));
                input_sample_r += self.b_r[71]
                    * (0.00217095395782931 + 0.10971764224593601 * f64::abs(self.b_r[71]));
                input_sample_r -= self.b_r[72]
                    * (0.01851381451105007 - 0.17214910008793413 * f64::abs(self.b_r[72]));
                input_sample_r -= self.b_r[73]
                    * (0.04722574936345419 - 0.14341588977845254 * f64::abs(self.b_r[73]));
                input_sample_r -= self.b_r[74]
                    * (0.07151540514482006 - 0.04684695724814321 * f64::abs(self.b_r[74]));
                input_sample_r -= self.b_r[75]
                    * (0.06827195484995092 + 0.07022207121861397 * f64::abs(self.b_r[75]));
                input_sample_r -= self.b_r[76]
                    * (0.03290227240464227 + 0.16328400808152735 * f64::abs(self.b_r[76]));
                input_sample_r += self.b_r[77]
                    * (0.01043861198275382 - 0.2018448612607628 * f64::abs(self.b_r[77]));
                input_sample_r += self.b_r[78]
                    * (0.03236563559476477 - 0.1712582130638092 * f64::abs(self.b_r[78]));
                input_sample_r += self.b_r[79]
                    * (0.02040121529932702 - 0.09103660189829657 * f64::abs(self.b_r[79]));
                input_sample_r -= self.b_r[80]
                    * (0.00509649513318102 + 0.01170360991547489 * f64::abs(self.b_r[80]));
                input_sample_r -= self.b_r[81]
                    * (0.01388353426600228 - 0.03588955538451771 * f64::abs(self.b_r[81]));
                input_sample_r -= self.b_r[82]
                    * (0.00523671715033842 - 0.07068798057534148 * f64::abs(self.b_r[82]));
                input_sample_r += self.b_r[83]
                    * (0.00665852487721137 + 0.11666210640054926 * f64::abs(self.b_r[83]));
                input_sample_r += self.b_r[84]
                    * (0.0159354083293929 + 0.15844892856402149 * f64::abs(self.b_r[84]));
                input_sample_r += self.b_r[85]
                    * (0.02080509201836796 + 0.1718627442006585 * f64::abs(self.b_r[85]));
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.079;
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
