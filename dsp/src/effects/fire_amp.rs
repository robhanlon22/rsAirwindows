//! FireAmp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "FireAmp",
    "rsfira",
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
    smooth_ll: f64,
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
    smooth_lr: f64,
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
            smooth_ll: 0.0,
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
            smooth_lr: 0.0,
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
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let startlevel: f64 = bassfill;
        let samplerate: f64 = sample_rate;
        let basstrim: f64 = bassfill / 16.0;
        let tone_eq = f64::from(control_tone) / samplerate * 22050.0;
        let eq: f64 = basstrim / samplerate * 22050.0;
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
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            let mut basscut_l: f64 = 0.98;
            let mut inputlevel_l: f64 = startlevel;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_al = self.iir_sample_al * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_al * basscut_l;
            input_sample_l = triode(input_sample_l);
            let mut bridgerectifier: f64 = self.smooth_al + input_sample_l;
            self.smooth_al = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_bl = self.iir_sample_bl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_bl * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_bl + input_sample_l;
            self.smooth_bl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            let mut basscut_r: f64 = 0.98;
            let mut inputlevel_r: f64 = startlevel;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_ar = self.iir_sample_ar * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_ar * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_ar + input_sample_r;
            self.smooth_ar = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_br = self.iir_sample_br * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_br * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_br + input_sample_r;
            self.smooth_br = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_cl = self.iir_sample_cl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_cl * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_cl + input_sample_l;
            self.smooth_cl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_dl = self.iir_sample_dl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_dl * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_dl + input_sample_l;
            self.smooth_dl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_cr = self.iir_sample_cr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_cr * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_cr + input_sample_r;
            self.smooth_cr = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_dr = self.iir_sample_dr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_dr * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_dr + input_sample_r;
            self.smooth_dr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_c.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_c.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_el = self.iir_sample_el * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_el * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_el + input_sample_l;
            self.smooth_el = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_fl = self.iir_sample_fl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_fl * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_fl + input_sample_l;
            self.smooth_fl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_er = self.iir_sample_er * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_er * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_er + input_sample_r;
            self.smooth_er = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_fr = self.iir_sample_fr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_fr * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_fr + input_sample_r;
            self.smooth_fr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_gl = self.iir_sample_gl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_gl * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_gl + input_sample_l;
            self.smooth_gl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_hl = self.iir_sample_hl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_hl * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_hl + input_sample_l;
            self.smooth_hl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_gr = self.iir_sample_gr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_gr * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_gr + input_sample_r;
            self.smooth_gr = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_hr = self.iir_sample_hr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_hr * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_hr + input_sample_r;
            self.smooth_hr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_il = self.iir_sample_il * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_il * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_il + input_sample_l;
            self.smooth_il = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_jl = self.iir_sample_jl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_jl * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_jl + input_sample_l;
            self.smooth_jl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_ir = self.iir_sample_ir * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_ir * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_ir + input_sample_r;
            self.smooth_ir = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_jr = self.iir_sample_jr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_jr * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_jr + input_sample_r;
            self.smooth_jr = input_sample_r;
            input_sample_r = bridgerectifier;
            out_sample = self.fix_f.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_f.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            inputlevel_l = (inputlevel_l * 7.0 + 1.0) / 8.0;
            self.iir_sample_kl = self.iir_sample_kl * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_kl * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_kl + input_sample_l;
            self.smooth_kl = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_l *= inputlevel_l;

            self.iir_sample_ll = self.iir_sample_ll * (1.0 - eq) + input_sample_l * eq;
            basscut_l *= bassfactor;
            input_sample_l -= self.iir_sample_ll * basscut_l;
            input_sample_l = triode(input_sample_l);
            bridgerectifier = self.smooth_ll + input_sample_l;
            self.smooth_ll = input_sample_l;
            input_sample_l = bridgerectifier;
            input_sample_r *= inputlevel_r;
            inputlevel_r = (inputlevel_r * 7.0 + 1.0) / 8.0;
            self.iir_sample_kr = self.iir_sample_kr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_kr * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_kr + input_sample_r;
            self.smooth_kr = input_sample_r;
            input_sample_r = bridgerectifier;
            input_sample_r *= inputlevel_r;

            self.iir_sample_lr = self.iir_sample_lr * (1.0 - eq) + input_sample_r * eq;
            basscut_r *= bassfactor;
            input_sample_r -= self.iir_sample_lr * basscut_r;
            input_sample_r = triode(input_sample_r);
            bridgerectifier = self.smooth_lr + input_sample_r;
            self.smooth_lr = input_sample_r;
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
            self.iir_sub_l = self.iir_sub_l * (1.0 - beq) + input_sample_l * beq;
            input_sample_l += self.iir_sub_l * bassfill * outputlevel;
            self.iir_sub_r = self.iir_sub_r * (1.0 - beq) + input_sample_r * beq;
            input_sample_r += self.iir_sub_r * bassfill * outputlevel;
            let mut randy: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.053;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.053;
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
                input_sample_l +=
                    self.b_l[1] * (1.316982503133084 - 0.08140616497621633 * f64::abs(self.b_l[1]));
                input_sample_l += self.b_l[2]
                    * (1.4722901694991533 - 0.27680278993637253 * f64::abs(self.b_l[2]));
                input_sample_l +=
                    self.b_l[3] * (1.3041010908604496 - 0.3562911343204649 * f64::abs(self.b_l[3]));
                input_sample_l += self.b_l[4]
                    * (0.8176621047455126 - 0.26808782337659753 * f64::abs(self.b_l[4]));
                input_sample_l += self.b_l[5]
                    * (0.19868872545506663 - 0.11105517193919669 * f64::abs(self.b_l[5]));
                input_sample_l -=
                    self.b_l[6] * (0.3911590913256704 - 0.1263062200268268 * f64::abs(self.b_l[6]));
                input_sample_l -=
                    self.b_l[7] * (0.7688189155934357 - 0.4087984950040314 * f64::abs(self.b_l[7]));
                input_sample_l -=
                    self.b_l[8] * (0.8714686178268034 - 0.595295604880006 * f64::abs(self.b_l[8]));
                input_sample_l -=
                    self.b_l[9] * (0.7950457593256367 - 0.608770475516118 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.6165301762240631 - 0.47662851438557335 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.40718195794382067 - 0.24955839378539713 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.31794900040616203 - 0.04169792259600613 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.41075032540217843 + 0.0036848399607628 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.5690135292217067 - 0.11027360805893105 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.6244322239188926 - 0.22198075154245228 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.534628567231292 - 0.22933544545324852 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.34441703361995046 - 0.12956809502269492 * f64::abs(self.b_l[17]));
                input_sample_l -= self.b_l[18]
                    * (0.13947052337867882 + 0.00339775055962799 * f64::abs(self.b_l[18]));
                input_sample_l += self.b_l[19]
                    * (0.03771252648928484 - 0.10863931549251718 * f64::abs(self.b_l[19]));
                input_sample_l += self.b_l[20]
                    * (0.18280210770271693 - 0.17413646599296417 * f64::abs(self.b_l[20]));
                input_sample_l += self.b_l[21]
                    * (0.24621986701761467 - 0.14547053270435095 * f64::abs(self.b_l[21]));
                input_sample_l += self.b_l[22]
                    * (0.2234707514273736 - 0.02493869490104031 * f64::abs(self.b_l[22]));
                input_sample_l += self.b_l[23]
                    * (0.14346348482123716 + 0.11284054747963246 * f64::abs(self.b_l[23]));
                input_sample_l += self.b_l[24]
                    * (0.00834364862916028 + 0.24284684053733926 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.11559740296078347 - 0.3262305443530454 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.1806760456128306 - 0.3231148155112248 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.22927997789035612 - 0.26991539052832925 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.28487666578669446 - 0.22437227250279349 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.3199297303715384 - 0.15289876100963865 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.35174606303520733 - 0.05656293023086628 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.36894898011375254 + 0.04333925421463558 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.32567576055307507 + 0.14594589410921388 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.27440135050585784 + 0.1552966739812252 * f64::abs(self.b_l[33]));
                input_sample_l -= self.b_l[34]
                    * (0.2199897378507809 + 0.05083553737157104 * f64::abs(self.b_l[34]));
                input_sample_l -= self.b_l[35]
                    * (0.10323624876862457 - 0.04651829594199963 * f64::abs(self.b_l[35]));
                input_sample_l += self.b_l[36]
                    * (0.02091603687851074 + 0.12000046818439322 * f64::abs(self.b_l[36]));
                input_sample_l += self.b_l[37]
                    * (0.11344930914138468 + 0.17697142512225839 * f64::abs(self.b_l[37]));
                input_sample_l += self.b_l[38]
                    * (0.22766779627643968 + 0.13645102964003858 * f64::abs(self.b_l[38]));
                input_sample_l += self.b_l[39]
                    * (0.3837830995363823 - 0.01997653307333791 * f64::abs(self.b_l[39]));
                input_sample_l += self.b_l[40]
                    * (0.5278940080456808 - 0.21409137428422448 * f64::abs(self.b_l[40]));
                input_sample_l += self.b_l[41]
                    * (0.5544463029693828 - 0.32331980931576626 * f64::abs(self.b_l[41]));
                input_sample_l += self.b_l[42]
                    * (0.423332376692646 - 0.2685584746304428 * f64::abs(self.b_l[42]));
                input_sample_l += self.b_l[43]
                    * (0.21942831522035078 - 0.12051365248820624 * f64::abs(self.b_l[43]));
                input_sample_l -= self.b_l[44]
                    * (0.00584169427830633 - 0.03706970171280329 * f64::abs(self.b_l[44]));
                input_sample_l -= self.b_l[45]
                    * (0.2427979912466035 - 0.17296440491477982 * f64::abs(self.b_l[45]));
                input_sample_l -= self.b_l[46]
                    * (0.40173760787507085 - 0.2171798983516335 * f64::abs(self.b_l[46]));
                input_sample_l -= self.b_l[47]
                    * (0.43930035724188155 - 0.164259284813782 * f64::abs(self.b_l[47]));
                input_sample_l -= self.b_l[48]
                    * (0.4106776593404181 - 0.10390115786636855 * f64::abs(self.b_l[48]));
                input_sample_l -= self.b_l[49]
                    * (0.34409235547165967 - 0.0726815937741192 * f64::abs(self.b_l[49]));
                input_sample_l -= self.b_l[50]
                    * (0.2654288312256815 - 0.05483457497365785 * f64::abs(self.b_l[50]));
                input_sample_l -= self.b_l[51]
                    * (0.220247547761388 - 0.06484897950087598 * f64::abs(self.b_l[51]));
                input_sample_l -= self.b_l[52]
                    * (0.20394367993632415 - 0.0874630973195218 * f64::abs(self.b_l[52]));
                input_sample_l -= self.b_l[53]
                    * (0.17565242431124092 - 0.0761130953807876 * f64::abs(self.b_l[53]));
                input_sample_l -= self.b_l[54]
                    * (0.10116623231246825 - 0.00642818706295112 * f64::abs(self.b_l[54]));
                input_sample_l -= self.b_l[55]
                    * (0.00782648272053632 + 0.08004141267685004 * f64::abs(self.b_l[55]));
                input_sample_l += self.b_l[56]
                    * (0.05059046006747323 - 0.1243667638754849 * f64::abs(self.b_l[56]));
                input_sample_l += self.b_l[57]
                    * (0.06241531553254467 - 0.11530779547021434 * f64::abs(self.b_l[57]));
                input_sample_l += self.b_l[58]
                    * (0.04952694587101836 - 0.08340945324333944 * f64::abs(self.b_l[58]));
                input_sample_l += self.b_l[59]
                    * (0.00843873294401687 - 0.03279659052562903 * f64::abs(self.b_l[59]));
                input_sample_l -= self.b_l[60]
                    * (0.05161338949440241 - 0.03428181149163798 * f64::abs(self.b_l[60]));
                input_sample_l -= self.b_l[61]
                    * (0.08165520146902012 - 0.0819674609228311 * f64::abs(self.b_l[61]));
                input_sample_l -= self.b_l[62]
                    * (0.0663953284993532 - 0.0979746278189633 * f64::abs(self.b_l[62]));
                input_sample_l -= self.b_l[63]
                    * (0.02953430910661621 - 0.09175612938515763 * f64::abs(self.b_l[63]));
                input_sample_l += self.b_l[64]
                    * (0.00741058547442938 + 0.05442091048731967 * f64::abs(self.b_l[64]));
                input_sample_l += self.b_l[65]
                    * (0.01832866125391727 + 0.00306243693643687 * f64::abs(self.b_l[65]));
                input_sample_l += self.b_l[66]
                    * (0.00526964230373573 - 0.0436410266113641 * f64::abs(self.b_l[66]));
                input_sample_l -= self.b_l[67]
                    * (0.003009843738482 + 0.0974273784127888 * f64::abs(self.b_l[67]));
                input_sample_l -= self.b_l[68]
                    * (0.00413616769576694 + 0.14380661694523073 * f64::abs(self.b_l[68]));
                input_sample_l -= self.b_l[69]
                    * (0.00588769034931419 + 0.16012843578892538 * f64::abs(self.b_l[69]));
                input_sample_l -= self.b_l[70]
                    * (0.00688588239450581 + 0.14074464279305798 * f64::abs(self.b_l[70]));
                input_sample_l -= self.b_l[71]
                    * (0.02277307992926315 + 0.07914752191801366 * f64::abs(self.b_l[71]));
                input_sample_l -= self.b_l[72]
                    * (0.04627166091180877 - 0.00192787268067208 * f64::abs(self.b_l[72]));
                input_sample_l -= self.b_l[73]
                    * (0.05562045897455786 - 0.05932868727665747 * f64::abs(self.b_l[73]));
                input_sample_l -= self.b_l[74]
                    * (0.05134243784922165 - 0.0824533479886809 * f64::abs(self.b_l[74]));
                input_sample_l -= self.b_l[75]
                    * (0.04719409472239919 - 0.07498680629253825 * f64::abs(self.b_l[75]));
                input_sample_l -= self.b_l[76]
                    * (0.05889738914266415 - 0.06116127018043697 * f64::abs(self.b_l[76]));
                input_sample_l -= self.b_l[77]
                    * (0.09428363535111127 - 0.06535868867863834 * f64::abs(self.b_l[77]));
                input_sample_l -= self.b_l[78]
                    * (0.15181756953225126 - 0.08982979655234427 * f64::abs(self.b_l[78]));
                input_sample_l -= self.b_l[79]
                    * (0.2087896945603667 - 0.10761070891499538 * f64::abs(self.b_l[79]));
                input_sample_l -= self.b_l[80]
                    * (0.2264788558181379 - 0.08462542510349125 * f64::abs(self.b_l[80]));
                input_sample_l -= self.b_l[81]
                    * (0.19723482443646323 - 0.02665160920736287 * f64::abs(self.b_l[81]));
                input_sample_l -= self.b_l[82]
                    * (0.16441643451155163 + 0.02314691954338197 * f64::abs(self.b_l[82]));
                input_sample_l -= self.b_l[83]
                    * (0.15201914054931515 + 0.04424903493886839 * f64::abs(self.b_l[83]));
                input_sample_l -= self.b_l[84]
                    * (0.15454370641307855 + 0.04223203797913008 * f64::abs(self.b_l[84]));
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.057;
                dry_sample_l = ((input_sample_l * (1.0 - randy) + self.last_cab_sample_l * randy)
                    * wet
                    + dry_sample_l * (1.0 - wet))
                    * outputlevel;
                self.last_cab_sample_l = input_sample_l;
                input_sample_l = dry_sample_l;
                temp = (input_sample_r + self.smooth_cab_ar) / 3.0;
                self.smooth_cab_ar = input_sample_r;
                input_sample_r = temp;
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
                input_sample_r +=
                    self.b_r[1] * (1.316982503133084 - 0.08140616497621633 * f64::abs(self.b_r[1]));
                input_sample_r += self.b_r[2]
                    * (1.4722901694991533 - 0.27680278993637253 * f64::abs(self.b_r[2]));
                input_sample_r +=
                    self.b_r[3] * (1.3041010908604496 - 0.3562911343204649 * f64::abs(self.b_r[3]));
                input_sample_r += self.b_r[4]
                    * (0.8176621047455126 - 0.26808782337659753 * f64::abs(self.b_r[4]));
                input_sample_r += self.b_r[5]
                    * (0.19868872545506663 - 0.11105517193919669 * f64::abs(self.b_r[5]));
                input_sample_r -=
                    self.b_r[6] * (0.3911590913256704 - 0.1263062200268268 * f64::abs(self.b_r[6]));
                input_sample_r -=
                    self.b_r[7] * (0.7688189155934357 - 0.4087984950040314 * f64::abs(self.b_r[7]));
                input_sample_r -=
                    self.b_r[8] * (0.8714686178268034 - 0.595295604880006 * f64::abs(self.b_r[8]));
                input_sample_r -=
                    self.b_r[9] * (0.7950457593256367 - 0.608770475516118 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.6165301762240631 - 0.47662851438557335 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.40718195794382067 - 0.24955839378539713 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.31794900040616203 - 0.04169792259600613 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.41075032540217843 + 0.0036848399607628 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.5690135292217067 - 0.11027360805893105 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.6244322239188926 - 0.22198075154245228 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.534628567231292 - 0.22933544545324852 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.34441703361995046 - 0.12956809502269492 * f64::abs(self.b_r[17]));
                input_sample_r -= self.b_r[18]
                    * (0.13947052337867882 + 0.00339775055962799 * f64::abs(self.b_r[18]));
                input_sample_r += self.b_r[19]
                    * (0.03771252648928484 - 0.10863931549251718 * f64::abs(self.b_r[19]));
                input_sample_r += self.b_r[20]
                    * (0.18280210770271693 - 0.17413646599296417 * f64::abs(self.b_r[20]));
                input_sample_r += self.b_r[21]
                    * (0.24621986701761467 - 0.14547053270435095 * f64::abs(self.b_r[21]));
                input_sample_r += self.b_r[22]
                    * (0.2234707514273736 - 0.02493869490104031 * f64::abs(self.b_r[22]));
                input_sample_r += self.b_r[23]
                    * (0.14346348482123716 + 0.11284054747963246 * f64::abs(self.b_r[23]));
                input_sample_r += self.b_r[24]
                    * (0.00834364862916028 + 0.24284684053733926 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.11559740296078347 - 0.3262305443530454 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.1806760456128306 - 0.3231148155112248 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.22927997789035612 - 0.26991539052832925 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.28487666578669446 - 0.22437227250279349 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.3199297303715384 - 0.15289876100963865 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.35174606303520733 - 0.05656293023086628 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.36894898011375254 + 0.04333925421463558 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.32567576055307507 + 0.14594589410921388 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.27440135050585784 + 0.1552966739812252 * f64::abs(self.b_r[33]));
                input_sample_r -= self.b_r[34]
                    * (0.2199897378507809 + 0.05083553737157104 * f64::abs(self.b_r[34]));
                input_sample_r -= self.b_r[35]
                    * (0.10323624876862457 - 0.04651829594199963 * f64::abs(self.b_r[35]));
                input_sample_r += self.b_r[36]
                    * (0.02091603687851074 + 0.12000046818439322 * f64::abs(self.b_r[36]));
                input_sample_r += self.b_r[37]
                    * (0.11344930914138468 + 0.17697142512225839 * f64::abs(self.b_r[37]));
                input_sample_r += self.b_r[38]
                    * (0.22766779627643968 + 0.13645102964003858 * f64::abs(self.b_r[38]));
                input_sample_r += self.b_r[39]
                    * (0.3837830995363823 - 0.01997653307333791 * f64::abs(self.b_r[39]));
                input_sample_r += self.b_r[40]
                    * (0.5278940080456808 - 0.21409137428422448 * f64::abs(self.b_r[40]));
                input_sample_r += self.b_r[41]
                    * (0.5544463029693828 - 0.32331980931576626 * f64::abs(self.b_r[41]));
                input_sample_r += self.b_r[42]
                    * (0.423332376692646 - 0.2685584746304428 * f64::abs(self.b_r[42]));
                input_sample_r += self.b_r[43]
                    * (0.21942831522035078 - 0.12051365248820624 * f64::abs(self.b_r[43]));
                input_sample_r -= self.b_r[44]
                    * (0.00584169427830633 - 0.03706970171280329 * f64::abs(self.b_r[44]));
                input_sample_r -= self.b_r[45]
                    * (0.2427979912466035 - 0.17296440491477982 * f64::abs(self.b_r[45]));
                input_sample_r -= self.b_r[46]
                    * (0.40173760787507085 - 0.2171798983516335 * f64::abs(self.b_r[46]));
                input_sample_r -= self.b_r[47]
                    * (0.43930035724188155 - 0.164259284813782 * f64::abs(self.b_r[47]));
                input_sample_r -= self.b_r[48]
                    * (0.4106776593404181 - 0.10390115786636855 * f64::abs(self.b_r[48]));
                input_sample_r -= self.b_r[49]
                    * (0.34409235547165967 - 0.0726815937741192 * f64::abs(self.b_r[49]));
                input_sample_r -= self.b_r[50]
                    * (0.2654288312256815 - 0.05483457497365785 * f64::abs(self.b_r[50]));
                input_sample_r -= self.b_r[51]
                    * (0.220247547761388 - 0.06484897950087598 * f64::abs(self.b_r[51]));
                input_sample_r -= self.b_r[52]
                    * (0.20394367993632415 - 0.0874630973195218 * f64::abs(self.b_r[52]));
                input_sample_r -= self.b_r[53]
                    * (0.17565242431124092 - 0.0761130953807876 * f64::abs(self.b_r[53]));
                input_sample_r -= self.b_r[54]
                    * (0.10116623231246825 - 0.00642818706295112 * f64::abs(self.b_r[54]));
                input_sample_r -= self.b_r[55]
                    * (0.00782648272053632 + 0.08004141267685004 * f64::abs(self.b_r[55]));
                input_sample_r += self.b_r[56]
                    * (0.05059046006747323 - 0.1243667638754849 * f64::abs(self.b_r[56]));
                input_sample_r += self.b_r[57]
                    * (0.06241531553254467 - 0.11530779547021434 * f64::abs(self.b_r[57]));
                input_sample_r += self.b_r[58]
                    * (0.04952694587101836 - 0.08340945324333944 * f64::abs(self.b_r[58]));
                input_sample_r += self.b_r[59]
                    * (0.00843873294401687 - 0.03279659052562903 * f64::abs(self.b_r[59]));
                input_sample_r -= self.b_r[60]
                    * (0.05161338949440241 - 0.03428181149163798 * f64::abs(self.b_r[60]));
                input_sample_r -= self.b_r[61]
                    * (0.08165520146902012 - 0.0819674609228311 * f64::abs(self.b_r[61]));
                input_sample_r -= self.b_r[62]
                    * (0.0663953284993532 - 0.0979746278189633 * f64::abs(self.b_r[62]));
                input_sample_r -= self.b_r[63]
                    * (0.02953430910661621 - 0.09175612938515763 * f64::abs(self.b_r[63]));
                input_sample_r += self.b_r[64]
                    * (0.00741058547442938 + 0.05442091048731967 * f64::abs(self.b_r[64]));
                input_sample_r += self.b_r[65]
                    * (0.01832866125391727 + 0.00306243693643687 * f64::abs(self.b_r[65]));
                input_sample_r += self.b_r[66]
                    * (0.00526964230373573 - 0.0436410266113641 * f64::abs(self.b_r[66]));
                input_sample_r -= self.b_r[67]
                    * (0.003009843738482 + 0.0974273784127888 * f64::abs(self.b_r[67]));
                input_sample_r -= self.b_r[68]
                    * (0.00413616769576694 + 0.14380661694523073 * f64::abs(self.b_r[68]));
                input_sample_r -= self.b_r[69]
                    * (0.00588769034931419 + 0.16012843578892538 * f64::abs(self.b_r[69]));
                input_sample_r -= self.b_r[70]
                    * (0.00688588239450581 + 0.14074464279305798 * f64::abs(self.b_r[70]));
                input_sample_r -= self.b_r[71]
                    * (0.02277307992926315 + 0.07914752191801366 * f64::abs(self.b_r[71]));
                input_sample_r -= self.b_r[72]
                    * (0.04627166091180877 - 0.00192787268067208 * f64::abs(self.b_r[72]));
                input_sample_r -= self.b_r[73]
                    * (0.05562045897455786 - 0.05932868727665747 * f64::abs(self.b_r[73]));
                input_sample_r -= self.b_r[74]
                    * (0.05134243784922165 - 0.0824533479886809 * f64::abs(self.b_r[74]));
                input_sample_r -= self.b_r[75]
                    * (0.04719409472239919 - 0.07498680629253825 * f64::abs(self.b_r[75]));
                input_sample_r -= self.b_r[76]
                    * (0.05889738914266415 - 0.06116127018043697 * f64::abs(self.b_r[76]));
                input_sample_r -= self.b_r[77]
                    * (0.09428363535111127 - 0.06535868867863834 * f64::abs(self.b_r[77]));
                input_sample_r -= self.b_r[78]
                    * (0.15181756953225126 - 0.08982979655234427 * f64::abs(self.b_r[78]));
                input_sample_r -= self.b_r[79]
                    * (0.2087896945603667 - 0.10761070891499538 * f64::abs(self.b_r[79]));
                input_sample_r -= self.b_r[80]
                    * (0.2264788558181379 - 0.08462542510349125 * f64::abs(self.b_r[80]));
                input_sample_r -= self.b_r[81]
                    * (0.19723482443646323 - 0.02665160920736287 * f64::abs(self.b_r[81]));
                input_sample_r -= self.b_r[82]
                    * (0.16441643451155163 + 0.02314691954338197 * f64::abs(self.b_r[82]));
                input_sample_r -= self.b_r[83]
                    * (0.15201914054931515 + 0.04424903493886839 * f64::abs(self.b_r[83]));
                input_sample_r -= self.b_r[84]
                    * (0.15454370641307855 + 0.04223203797913008 * f64::abs(self.b_r[84]));
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.057;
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
// Keep the cubic stage inside its zero crossings even at full drive.
fn triode(input: f64) -> f64 {
    let x = input.clamp(-1.0 / 0.654, 1.0 / 0.654);
    x - x * (x.abs() * 0.654) * (x.abs() * 0.654)
}
