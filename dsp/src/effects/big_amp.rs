//! BigAmp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BigAmp",
    "rsbiga",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Tone", 0.5),
        Parameter::new("Output", 0.8),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    last_sample_l: f64,
    store_sample_l: f64,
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
    odd_l: Box<[f64]>,
    even_l: Box<[f64]>,
    last_sample_r: f64,
    store_sample_r: f64,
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
            last_sample_l: 0.0,
            store_sample_l: 0.0,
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
            odd_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.odd_l), 0.0, 257),
            even_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.even_l), 0.0, 257),
            last_sample_r: 0.0,
            store_sample_r: 0.0,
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
        let basstrim = f64::from(control_tone);
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let bleed: f64 = outputlevel / 16.0;
        let inputlevel: f64 = bassfill * 3.0;
        let samplerate: f64 = sample_rate;
        let eq = f64::from(control_tone) / samplerate * 22050.0;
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
            let mut skew_l: f64 = input_sample_l - self.last_sample_l;
            self.last_sample_l = input_sample_l;
            let mut bridgerectifier = f64::abs(skew_l);
            if bridgerectifier > 3.1415926 {
                bridgerectifier = 3.1415926;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if skew_l > 0.0 {
                skew_l = bridgerectifier;
            } else {
                skew_l = -bridgerectifier;
            }
            skew_l *= input_sample_l;
            skew_l = (skew_l + skew_l * basstrim) / 2.0;
            input_sample_l *= basstrim;
            let mut skew_r: f64 = input_sample_r - self.last_sample_r;
            self.last_sample_r = input_sample_r;
            bridgerectifier = f64::abs(skew_r);
            if bridgerectifier > 3.1415926 {
                bridgerectifier = 3.1415926;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if skew_r > 0.0 {
                skew_r = bridgerectifier;
            } else {
                skew_r = -bridgerectifier;
            }
            skew_r *= input_sample_r;
            skew_r = (skew_r + skew_r * basstrim) / 2.0;
            input_sample_r *= basstrim;
            let mut basscut: f64 = basstrim;
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
            let mut offset_l: f64 = 1.0 - eq + f64::abs(input_sample_l) * eq;
            offset_l = offset_l.clamp(0.0, 1.0);
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l -= self.iir_sample_al * basscut;
            bridgerectifier = f64::abs(input_sample_l) + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    + bridgerectifier * (1.57079633 + skew_l);
            } else {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    - bridgerectifier * (1.57079633 + skew_l);
            }
            self.iir_sample_bl =
                self.iir_sample_bl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l -= self.iir_sample_bl * basscut;
            input_sample_r *= inputlevel;
            let mut offset_r: f64 = 1.0 - eq + f64::abs(input_sample_r) * eq;
            offset_r = offset_r.clamp(0.0, 1.0);
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r -= self.iir_sample_ar * basscut;
            bridgerectifier = f64::abs(input_sample_r) + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    + bridgerectifier * (1.57079633 + skew_r);
            } else {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    - bridgerectifier * (1.57079633 + skew_r);
            }
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r -= self.iir_sample_br * basscut;
            basscut /= 2.0;
            out_sample = self.fix_c.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_c.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
            skew_l /= 2.0;
            offset_l = (1.0 + offset_l) / 2.0;
            bridgerectifier = f64::abs(input_sample_l) + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    + bridgerectifier * (1.57079633 + skew_l);
            } else {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    - bridgerectifier * (1.57079633 + skew_l);
            }
            self.iir_sample_cl =
                self.iir_sample_cl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l -= self.iir_sample_cl * basscut;
            self.iir_sample_dl =
                self.iir_sample_dl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l = self.iir_sample_dl;
            input_sample_r *= inputlevel;
            offset_r = (1.0 + offset_r) / 2.0;
            bridgerectifier = f64::abs(input_sample_r) + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    + bridgerectifier * (1.57079633 + skew_r);
            } else {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    - bridgerectifier * (1.57079633 + skew_r);
            }
            self.iir_sample_cr =
                self.iir_sample_cr * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r -= self.iir_sample_cr * basscut;
            basscut /= 2.0;
            self.iir_sample_dr =
                self.iir_sample_dr * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r = self.iir_sample_dr;
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
            skew_l /= 2.0;
            offset_l = (1.0 + offset_l) / 2.0;
            bridgerectifier = f64::abs(input_sample_l) + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    + bridgerectifier * (1.57079633 + skew_l);
            } else {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    - bridgerectifier * (1.57079633 + skew_l);
            }
            self.iir_sample_el =
                self.iir_sample_el * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l -= self.iir_sample_el * basscut;
            self.iir_sample_fl =
                self.iir_sample_fl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l = self.iir_sample_fl;
            input_sample_r *= inputlevel;
            skew_r /= 2.0;
            offset_r = (1.0 + offset_r) / 2.0;
            bridgerectifier = f64::abs(input_sample_r) + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    + bridgerectifier * (1.57079633 + skew_r);
            } else {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    - bridgerectifier * (1.57079633 + skew_r);
            }
            self.iir_sample_er =
                self.iir_sample_er * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r -= self.iir_sample_er * basscut;
            self.iir_sample_fr =
                self.iir_sample_fr * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r = self.iir_sample_fr;
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
            skew_l /= 2.0;
            offset_l = (1.0 + offset_l) / 2.0;
            bridgerectifier = f64::abs(input_sample_l) + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    + bridgerectifier * (1.57079633 + skew_l);
            } else {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    - bridgerectifier * (1.57079633 + skew_l);
            }
            self.iir_sample_gl =
                self.iir_sample_gl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l = self.iir_sample_gl;
            self.iir_sample_hl =
                self.iir_sample_hl * (1.0 - offset_l * beq) + input_sample_l * (offset_l * beq);
            input_sample_r *= inputlevel;
            skew_r /= 2.0;
            offset_r = (1.0 + offset_r) / 2.0;
            bridgerectifier = f64::abs(input_sample_r) + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    + bridgerectifier * (1.57079633 + skew_r);
            } else {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    - bridgerectifier * (1.57079633 + skew_r);
            }
            self.iir_sample_gr =
                self.iir_sample_gr * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r = self.iir_sample_gr;
            self.iir_sample_hr =
                self.iir_sample_hr * (1.0 - offset_r * beq) + input_sample_r * (offset_r * beq);
            if self.count < 0 || self.count > 128 {
                self.count = 128;
            }
            let result_bl: f64;
            let result_br: f64;
            if self.flip {
                self.odd_l[(self.count + 128) as usize] = {
                    self.odd_l[self.count as usize] = self.iir_sample_hl;
                    self.odd_l[self.count as usize]
                };
                result_bl = self.odd_l[(self.count + down) as usize]
                    + self.odd_l[(self.count + side) as usize]
                    + self.odd_l[(self.count + diagonal) as usize];
                self.odd_r[(self.count + 128) as usize] = {
                    self.odd_r[self.count as usize] = self.iir_sample_hr;
                    self.odd_r[self.count as usize]
                };
                result_br = self.odd_r[(self.count + down) as usize]
                    + self.odd_r[(self.count + side) as usize]
                    + self.odd_r[(self.count + diagonal) as usize];
            } else {
                self.even_l[(self.count + 128) as usize] = {
                    self.even_l[self.count as usize] = self.iir_sample_hl;
                    self.even_l[self.count as usize]
                };
                result_bl = self.even_l[(self.count + down) as usize]
                    + self.even_l[(self.count + side) as usize]
                    + self.even_l[(self.count + diagonal) as usize];
                self.even_r[(self.count + 128) as usize] = {
                    self.even_r[self.count as usize] = self.iir_sample_hr;
                    self.even_r[self.count as usize]
                };
                result_br = self.even_r[(self.count + down) as usize]
                    + self.even_r[(self.count + side) as usize]
                    + self.even_r[(self.count + diagonal) as usize];
            }
            self.count -= 1;
            self.iir_sample_il =
                self.iir_sample_il * (1.0 - offset_l * beq) + result_bl * (offset_l * beq);
            input_sample_l += self.iir_sample_il * bleed;
            self.iir_sample_jl =
                self.iir_sample_jl * (1.0 - offset_l * beq) + input_sample_l * (offset_l * beq);
            input_sample_l += self.iir_sample_jl * bassfill;
            input_sample_l = f64::sin(input_sample_l * outputlevel);
            let mut randy: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.04;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            self.iir_sample_ir =
                self.iir_sample_ir * (1.0 - offset_r * beq) + result_br * (offset_r * beq);
            input_sample_r += self.iir_sample_ir * bleed;
            self.iir_sample_jr =
                self.iir_sample_jr * (1.0 - offset_r * beq) + input_sample_r * (offset_r * beq);
            input_sample_r += self.iir_sample_jr * bassfill;
            input_sample_r = f64::sin(input_sample_r * outputlevel);
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.04;
            input_sample_r =
                (input_sample_r * (1.0 - randy) + self.store_sample_r * randy) * outputlevel;
            self.store_sample_r = input_sample_r;
            out_sample = self.fix_f.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_f.right(input_sample_r);
            input_sample_r = out_sample;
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
                    * (1.3547203140549424 + 0.00220914099195157 * f64::abs(self.b_l[1]));
                input_sample_l +=
                    self.b_l[2] * (1.63534207755253 - 0.11406232654509685 * f64::abs(self.b_l[2]));
                input_sample_l += self.b_l[3]
                    * (1.8233457569152587 - 0.42647194712964054 * f64::abs(self.b_l[3]));
                input_sample_l +=
                    self.b_l[4] * (1.8615638623540587 - 0.7674418788758659 * f64::abs(self.b_l[4]));
                input_sample_l +=
                    self.b_l[5] * (1.673327393388526 - 0.9516199732429301 * f64::abs(self.b_l[5]));
                input_sample_l +=
                    self.b_l[6] * (1.2505413079489902 - 0.9841043351457286 * f64::abs(self.b_l[6]));
                input_sample_l +=
                    self.b_l[7] * (0.7004912104728174 - 0.8737561211071899 * f64::abs(self.b_l[7]));
                input_sample_l +=
                    self.b_l[8] * (0.1529179144808156 - 0.6119526602451905 * f64::abs(self.b_l[8]));
                input_sample_l -= self.b_l[9]
                    * (0.37301992914152693 + 0.16755422915252094 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.7656853922849843 - 0.28554435228965386 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.9572656874993737 - 0.6165971916280605 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (1.0127355219391103 - 0.8182728840794395 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.9392010811723445 - 0.8007711186420587 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.7983189883295397 - 0.6581475033969441 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.6420008810045231 - 0.4613583300123262 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.4880730280282213 - 0.15506178974799034 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.3654517150194798 + 0.1612610376937672 * f64::abs(self.b_l[17]));
                input_sample_l -= self.b_l[18]
                    * (0.31469581455759105 + 0.3225087003905395 * f64::abs(self.b_l[18]));
                input_sample_l -= self.b_l[19]
                    * (0.368935348179458 + 0.25409418897237473 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.41092557722975687 + 0.131147304888783 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.38584044480710594 + 0.06825323739722661 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.3337843400717867 + 0.04144255489164217 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.26144203061699706 + 0.06031313105098152 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.258183420009205 + 0.03642289242586355 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.2809601849882266 + 0.00976973667327174 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.25845682019095384 + 0.02749015358080831 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.26655607865953096 - 0.0032983967545569 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.3059008502693852 - 0.07375043215328811 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.328756839164709 - 0.12454134857516502 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.3816664318050656 - 0.1997391142860999 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.490681869372896 - 0.34785166842136384 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.6027475386762278 - 0.48685038872711034 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.6594467862709064 - 0.4984465788597552 * f64::abs(self.b_l[33]));
                input_sample_l -= self.b_l[34]
                    * (0.6448895580871729 - 0.4051440649980699 * f64::abs(self.b_l[34]));
                input_sample_l -= self.b_l[35]
                    * (0.5581873035343435 - 0.28029870614987346 * f64::abs(self.b_l[35]));
                input_sample_l -= self.b_l[36]
                    * (0.43110859113387556 - 0.15373504582939335 * f64::abs(self.b_l[36]));
                input_sample_l -= self.b_l[37]
                    * (0.3772689496609627 - 0.11570983506028532 * f64::abs(self.b_l[37]));
                input_sample_l -= self.b_l[38]
                    * (0.39953242355200935 - 0.17879231130484088 * f64::abs(self.b_l[38]));
                input_sample_l -= self.b_l[39]
                    * (0.36726676379100875 - 0.22013553023983223 * f64::abs(self.b_l[39]));
                input_sample_l -= self.b_l[40]
                    * (0.27187029469227386 - 0.18461171768478427 * f64::abs(self.b_l[40]));
                input_sample_l -= self.b_l[41]
                    * (0.21109334552321635 - 0.1449748131808357 * f64::abs(self.b_l[41]));
                input_sample_l -= self.b_l[42]
                    * (0.19808797405293213 - 0.1491657992818694 * f64::abs(self.b_l[42]));
                input_sample_l -= self.b_l[43]
                    * (0.1628792678549567 - 0.15146098461120627 * f64::abs(self.b_l[43]));
                input_sample_l -= self.b_l[44]
                    * (0.1108662147716336 - 0.13182973443924018 * f64::abs(self.b_l[44]));
                input_sample_l -= self.b_l[45]
                    * (0.0753104323689056 - 0.08062172796472888 * f64::abs(self.b_l[45]));
                input_sample_l -= self.b_l[46]
                    * (0.01747364473230771 + 0.02201865873632456 * f64::abs(self.b_l[46]));
                input_sample_l += self.b_l[47]
                    * (0.03080279125662693 - 0.087217562409721 * f64::abs(self.b_l[47]));
                input_sample_l += self.b_l[48]
                    * (0.02354148659185142 - 0.06376361763053796 * f64::abs(self.b_l[48]));
                input_sample_l -= self.b_l[49]
                    * (0.02835772372098715 + 0.00589978513642627 * f64::abs(self.b_l[49]));
                input_sample_l -= self.b_l[50]
                    * (0.08983370744565244 - 0.02350960427706536 * f64::abs(self.b_l[50]));
                input_sample_l -= self.b_l[51]
                    * (0.1414894762005538 - 0.03329826628693369 * f64::abs(self.b_l[51]));
                input_sample_l -= self.b_l[52]
                    * (0.1757650267457258 - 0.0650754665124188 * f64::abs(self.b_l[52]));
                input_sample_l -= self.b_l[53]
                    * (0.1716886566657386 - 0.07734801128437317 * f64::abs(self.b_l[53]));
                input_sample_l -= self.b_l[54]
                    * (0.14107027738292105 - 0.03136459344220402 * f64::abs(self.b_l[54]));
                input_sample_l -= self.b_l[55]
                    * (0.12287163395380074 + 0.01933408169185258 * f64::abs(self.b_l[55]));
                input_sample_l -= self.b_l[56]
                    * (0.12276622398112971 + 0.01983508766241737 * f64::abs(self.b_l[56]));
                input_sample_l -= self.b_l[57]
                    * (0.12349721440213673 - 0.01111031415304768 * f64::abs(self.b_l[57]));
                input_sample_l -= self.b_l[58]
                    * (0.08649454142716655 + 0.02252815645513927 * f64::abs(self.b_l[58]));
                input_sample_l -= self.b_l[59]
                    * (0.00953083685474757 + 0.13778878548343007 * f64::abs(self.b_l[59]));
                input_sample_l += self.b_l[60]
                    * (0.06045983158868478 - 0.23966318224935096 * f64::abs(self.b_l[60]));
                input_sample_l += self.b_l[61]
                    * (0.09053229817093242 - 0.27190119941572544 * f64::abs(self.b_l[61]));
                input_sample_l += self.b_l[62]
                    * (0.08112662178843048 - 0.22456862606452327 * f64::abs(self.b_l[62]));
                input_sample_l += self.b_l[63]
                    * (0.0750352568624373 - 0.14330154410548213 * f64::abs(self.b_l[63]));
                input_sample_l += self.b_l[64]
                    * (0.07372595404399729 - 0.06185193766408734 * f64::abs(self.b_l[64]));
                input_sample_l += self.b_l[65]
                    * (0.06073789200080433 + 0.01261857435786178 * f64::abs(self.b_l[65]));
                input_sample_l += self.b_l[66]
                    * (0.04616712695742254 + 0.05851771967084609 * f64::abs(self.b_l[66]));
                input_sample_l += self.b_l[67]
                    * (0.010362355103459 + 0.08286534414423796 * f64::abs(self.b_l[67]));
                input_sample_l -= self.b_l[68]
                    * (0.03708389413229191 - 0.06695282381039531 * f64::abs(self.b_l[68]));
                input_sample_l -= self.b_l[69]
                    * (0.07092204876981217 - 0.01915829199112784 * f64::abs(self.b_l[69]));
                input_sample_l -= self.b_l[70]
                    * (0.09443579589460312 + 0.01210082455316246 * f64::abs(self.b_l[70]));
                input_sample_l -= self.b_l[71]
                    * (0.07824038577769601 + 0.06121988546065113 * f64::abs(self.b_l[71]));
                input_sample_l -= self.b_l[72]
                    * (0.00854730633079399 + 0.14468518752295506 * f64::abs(self.b_l[72]));
                input_sample_l += self.b_l[73]
                    * (0.06845589924191028 - 0.18902431382592944 * f64::abs(self.b_l[73]));
                input_sample_l += self.b_l[74]
                    * (0.10351569998375465 - 0.13204443060279647 * f64::abs(self.b_l[74]));
                input_sample_l += self.b_l[75]
                    * (0.1051336875853218 - 0.02993199294485649 * f64::abs(self.b_l[75]));
                input_sample_l += self.b_l[76]
                    * (0.08896978950235003 + 0.04074499273825906 * f64::abs(self.b_l[76]));
                input_sample_l += self.b_l[77]
                    * (0.0369753773405098 + 0.09217751130846838 * f64::abs(self.b_l[77]));
                input_sample_l -= self.b_l[78]
                    * (0.04014322441280276 - 0.14062297149365666 * f64::abs(self.b_l[78]));
                input_sample_l -= self.b_l[79]
                    * (0.10505934581398618 - 0.16988861157275814 * f64::abs(self.b_l[79]));
                input_sample_l -= self.b_l[80]
                    * (0.13937661651676272 - 0.15083294570551492 * f64::abs(self.b_l[80]));
                input_sample_l -= self.b_l[81]
                    * (0.1318345884510844 - 0.06657454442471208 * f64::abs(self.b_l[81]));
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.05;
                dry_sample_l = ((input_sample_l * (1.0 - randy) + self.last_cab_sample_l * randy)
                    * wet
                    + dry_sample_l * (1.0 - wet))
                    * outputlevel;
                self.last_cab_sample_l = input_sample_l;
                input_sample_l = dry_sample_l;
                temp = (input_sample_r + self.smooth_cab_ar) / 3.0;
                self.smooth_cab_ar = input_sample_r;
                input_sample_r = temp;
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
                    * (1.3547203140549424 + 0.00220914099195157 * f64::abs(self.b_r[1]));
                input_sample_r +=
                    self.b_r[2] * (1.63534207755253 - 0.11406232654509685 * f64::abs(self.b_r[2]));
                input_sample_r += self.b_r[3]
                    * (1.8233457569152587 - 0.42647194712964054 * f64::abs(self.b_r[3]));
                input_sample_r +=
                    self.b_r[4] * (1.8615638623540587 - 0.7674418788758659 * f64::abs(self.b_r[4]));
                input_sample_r +=
                    self.b_r[5] * (1.673327393388526 - 0.9516199732429301 * f64::abs(self.b_r[5]));
                input_sample_r +=
                    self.b_r[6] * (1.2505413079489902 - 0.9841043351457286 * f64::abs(self.b_r[6]));
                input_sample_r +=
                    self.b_r[7] * (0.7004912104728174 - 0.8737561211071899 * f64::abs(self.b_r[7]));
                input_sample_r +=
                    self.b_r[8] * (0.1529179144808156 - 0.6119526602451905 * f64::abs(self.b_r[8]));
                input_sample_r -= self.b_r[9]
                    * (0.37301992914152693 + 0.16755422915252094 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.7656853922849843 - 0.28554435228965386 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.9572656874993737 - 0.6165971916280605 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (1.0127355219391103 - 0.8182728840794395 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.9392010811723445 - 0.8007711186420587 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.7983189883295397 - 0.6581475033969441 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.6420008810045231 - 0.4613583300123262 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.4880730280282213 - 0.15506178974799034 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.3654517150194798 + 0.1612610376937672 * f64::abs(self.b_r[17]));
                input_sample_r -= self.b_r[18]
                    * (0.31469581455759105 + 0.3225087003905395 * f64::abs(self.b_r[18]));
                input_sample_r -= self.b_r[19]
                    * (0.368935348179458 + 0.25409418897237473 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.41092557722975687 + 0.131147304888783 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.38584044480710594 + 0.06825323739722661 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.3337843400717867 + 0.04144255489164217 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.26144203061699706 + 0.06031313105098152 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.258183420009205 + 0.03642289242586355 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.2809601849882266 + 0.00976973667327174 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.25845682019095384 + 0.02749015358080831 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.26655607865953096 - 0.0032983967545569 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.3059008502693852 - 0.07375043215328811 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.328756839164709 - 0.12454134857516502 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.3816664318050656 - 0.1997391142860999 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.490681869372896 - 0.34785166842136384 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.6027475386762278 - 0.48685038872711034 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.6594467862709064 - 0.4984465788597552 * f64::abs(self.b_r[33]));
                input_sample_r -= self.b_r[34]
                    * (0.6448895580871729 - 0.4051440649980699 * f64::abs(self.b_r[34]));
                input_sample_r -= self.b_r[35]
                    * (0.5581873035343435 - 0.28029870614987346 * f64::abs(self.b_r[35]));
                input_sample_r -= self.b_r[36]
                    * (0.43110859113387556 - 0.15373504582939335 * f64::abs(self.b_r[36]));
                input_sample_r -= self.b_r[37]
                    * (0.3772689496609627 - 0.11570983506028532 * f64::abs(self.b_r[37]));
                input_sample_r -= self.b_r[38]
                    * (0.39953242355200935 - 0.17879231130484088 * f64::abs(self.b_r[38]));
                input_sample_r -= self.b_r[39]
                    * (0.36726676379100875 - 0.22013553023983223 * f64::abs(self.b_r[39]));
                input_sample_r -= self.b_r[40]
                    * (0.27187029469227386 - 0.18461171768478427 * f64::abs(self.b_r[40]));
                input_sample_r -= self.b_r[41]
                    * (0.21109334552321635 - 0.1449748131808357 * f64::abs(self.b_r[41]));
                input_sample_r -= self.b_r[42]
                    * (0.19808797405293213 - 0.1491657992818694 * f64::abs(self.b_r[42]));
                input_sample_r -= self.b_r[43]
                    * (0.1628792678549567 - 0.15146098461120627 * f64::abs(self.b_r[43]));
                input_sample_r -= self.b_r[44]
                    * (0.1108662147716336 - 0.13182973443924018 * f64::abs(self.b_r[44]));
                input_sample_r -= self.b_r[45]
                    * (0.0753104323689056 - 0.08062172796472888 * f64::abs(self.b_r[45]));
                input_sample_r -= self.b_r[46]
                    * (0.01747364473230771 + 0.02201865873632456 * f64::abs(self.b_r[46]));
                input_sample_r += self.b_r[47]
                    * (0.03080279125662693 - 0.087217562409721 * f64::abs(self.b_r[47]));
                input_sample_r += self.b_r[48]
                    * (0.02354148659185142 - 0.06376361763053796 * f64::abs(self.b_r[48]));
                input_sample_r -= self.b_r[49]
                    * (0.02835772372098715 + 0.00589978513642627 * f64::abs(self.b_r[49]));
                input_sample_r -= self.b_r[50]
                    * (0.08983370744565244 - 0.02350960427706536 * f64::abs(self.b_r[50]));
                input_sample_r -= self.b_r[51]
                    * (0.1414894762005538 - 0.03329826628693369 * f64::abs(self.b_r[51]));
                input_sample_r -= self.b_r[52]
                    * (0.1757650267457258 - 0.0650754665124188 * f64::abs(self.b_r[52]));
                input_sample_r -= self.b_r[53]
                    * (0.1716886566657386 - 0.07734801128437317 * f64::abs(self.b_r[53]));
                input_sample_r -= self.b_r[54]
                    * (0.14107027738292105 - 0.03136459344220402 * f64::abs(self.b_r[54]));
                input_sample_r -= self.b_r[55]
                    * (0.12287163395380074 + 0.01933408169185258 * f64::abs(self.b_r[55]));
                input_sample_r -= self.b_r[56]
                    * (0.12276622398112971 + 0.01983508766241737 * f64::abs(self.b_r[56]));
                input_sample_r -= self.b_r[57]
                    * (0.12349721440213673 - 0.01111031415304768 * f64::abs(self.b_r[57]));
                input_sample_r -= self.b_r[58]
                    * (0.08649454142716655 + 0.02252815645513927 * f64::abs(self.b_r[58]));
                input_sample_r -= self.b_r[59]
                    * (0.00953083685474757 + 0.13778878548343007 * f64::abs(self.b_r[59]));
                input_sample_r += self.b_r[60]
                    * (0.06045983158868478 - 0.23966318224935096 * f64::abs(self.b_r[60]));
                input_sample_r += self.b_r[61]
                    * (0.09053229817093242 - 0.27190119941572544 * f64::abs(self.b_r[61]));
                input_sample_r += self.b_r[62]
                    * (0.08112662178843048 - 0.22456862606452327 * f64::abs(self.b_r[62]));
                input_sample_r += self.b_r[63]
                    * (0.0750352568624373 - 0.14330154410548213 * f64::abs(self.b_r[63]));
                input_sample_r += self.b_r[64]
                    * (0.07372595404399729 - 0.06185193766408734 * f64::abs(self.b_r[64]));
                input_sample_r += self.b_r[65]
                    * (0.06073789200080433 + 0.01261857435786178 * f64::abs(self.b_r[65]));
                input_sample_r += self.b_r[66]
                    * (0.04616712695742254 + 0.05851771967084609 * f64::abs(self.b_r[66]));
                input_sample_r += self.b_r[67]
                    * (0.010362355103459 + 0.08286534414423796 * f64::abs(self.b_r[67]));
                input_sample_r -= self.b_r[68]
                    * (0.03708389413229191 - 0.06695282381039531 * f64::abs(self.b_r[68]));
                input_sample_r -= self.b_r[69]
                    * (0.07092204876981217 - 0.01915829199112784 * f64::abs(self.b_r[69]));
                input_sample_r -= self.b_r[70]
                    * (0.09443579589460312 + 0.01210082455316246 * f64::abs(self.b_r[70]));
                input_sample_r -= self.b_r[71]
                    * (0.07824038577769601 + 0.06121988546065113 * f64::abs(self.b_r[71]));
                input_sample_r -= self.b_r[72]
                    * (0.00854730633079399 + 0.14468518752295506 * f64::abs(self.b_r[72]));
                input_sample_r += self.b_r[73]
                    * (0.06845589924191028 - 0.18902431382592944 * f64::abs(self.b_r[73]));
                input_sample_r += self.b_r[74]
                    * (0.10351569998375465 - 0.13204443060279647 * f64::abs(self.b_r[74]));
                input_sample_r += self.b_r[75]
                    * (0.1051336875853218 - 0.02993199294485649 * f64::abs(self.b_r[75]));
                input_sample_r += self.b_r[76]
                    * (0.08896978950235003 + 0.04074499273825906 * f64::abs(self.b_r[76]));
                input_sample_r += self.b_r[77]
                    * (0.0369753773405098 + 0.09217751130846838 * f64::abs(self.b_r[77]));
                input_sample_r -= self.b_r[78]
                    * (0.04014322441280276 - 0.14062297149365666 * f64::abs(self.b_r[78]));
                input_sample_r -= self.b_r[79]
                    * (0.10505934581398618 - 0.16988861157275814 * f64::abs(self.b_r[79]));
                input_sample_r -= self.b_r[80]
                    * (0.13937661651676272 - 0.15083294570551492 * f64::abs(self.b_r[80]));
                input_sample_r -= self.b_r[81]
                    * (0.1318345884510844 - 0.06657454442471208 * f64::abs(self.b_r[81]));
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.05;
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
