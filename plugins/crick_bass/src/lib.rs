//! CrickBass · Airwindows (MIT)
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
    "CrickBass",
    "rscrik",
    &[Parameter::new("Drive", 0.5), Parameter::new("Tone", 0.5)],
);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    last_a_sample_l: f64,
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
    cabinet_l: History<{ cabinets::BASS_AMP.len() }>,
    smooth_cab_al: f64,
    smooth_cab_bl: f64,
    last_a_sample_r: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_cr: f64,
    iir_sample_dr: f64,
    iir_sample_er: f64,
    odd_ar: f64,
    odd_br: f64,
    odd_cr: f64,
    odd_dr: f64,
    even_ar: f64,
    even_br: f64,
    even_cr: f64,
    even_dr: f64,
    cabinet_r: History<{ cabinets::SMALL_COMBO.len() }>,
    smooth_cab_ar: f64,
    smooth_cab_br: f64,
    smooth_l: [f64; 3],
    interpolation: resample::Interpolator,
    flip: bool,
    count: i32,
    fix_a: biquad::Stereo,
    fix_b: biquad::Stereo,
    fix_c: biquad::Stereo,
    fix_d: biquad::Stereo,
    fix_e: biquad::Stereo,
    fix_f: biquad::Stereo,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: noise::Stereo::default(),
            last_a_sample_l: 0.0,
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
            odd_l: buffer(old.as_deref_mut().map(|s| &mut s.odd_l), 0.0, 257),
            even_l: buffer(old.map(|s| &mut s.even_l), 0.0, 257),
            cabinet_l: History::default(),
            smooth_cab_al: 0.0,
            smooth_cab_bl: 0.0,
            last_a_sample_r: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            iir_sample_cr: 0.0,
            iir_sample_dr: 0.0,
            iir_sample_er: 0.0,
            odd_ar: 0.0,
            odd_br: 0.0,
            odd_cr: 0.0,
            odd_dr: 0.0,
            even_ar: 0.0,
            even_br: 0.0,
            even_cr: 0.0,
            even_dr: 0.0,
            cabinet_r: History::default(),
            smooth_cab_ar: 0.0,
            smooth_cab_br: 0.0,
            smooth_l: [0.0; 3],
            interpolation: resample::Interpolator::default(),
            flip: false,
            count: 0,
            fix_a: Default::default(),
            fix_b: Default::default(),
            fix_c: Default::default(),
            fix_d: Default::default(),
            fix_e: Default::default(),
            fix_f: Default::default(),
            last_sample_r: 0.0,
            intermediate_r: [0.0; 16],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_drive, control_tone] = params;
        let overallscale = math::scale(sample_rate);
        let cycle_end = self.interpolation.configure(overallscale);
        let inputlevel_l = f64::powf(f64::from(control_drive) + 0.5, 2.0);
        let inputlevel_h: f64 = inputlevel_l * 4.0;
        let basstrim_h = f64::from(control_tone) * 0.6 + 0.2;
        let basstrim_l: f64 = basstrim_h * 0.618;
        let eql: f64 = basstrim_l / sample_rate * 22050.0;
        let eqh: f64 = basstrim_h / sample_rate * 22050.0;
        let beq: f64 = 0.0625 / sample_rate * 22050.0;
        let mut diagonal: i32 = (0.000861678 * sample_rate) as i32;
        if diagonal > 127 {
            diagonal = 127;
        }
        let side: i32 = (f64::from(diagonal) / 1.4142135623730951) as i32;
        let down: i32 = (side + diagonal) / 2;
        let skewlevel = f64::powf(basstrim_h, 2.0);
        let mut cutoff: f64 = (15000.0 + basstrim_h * 10000.0) / sample_rate;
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
            let mut out_sample: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
            let mut skew_l: f64 = input_sample_l - self.last_a_sample_l;
            self.last_a_sample_l = input_sample_l;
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
            skew_l = (skew_l + skew_l * basstrim_l) / 2.0;
            input_sample_l *= basstrim_l;
            let basscut: f64 = basstrim_l;
            let mut skew_r: f64 = input_sample_r - self.last_a_sample_r;
            self.last_a_sample_r = input_sample_r;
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
            skew_r *= skewlevel;
            input_sample_r *= basstrim_h;
            input_sample_r *= inputlevel_h;
            let mut offset_r: f64 = 1.0 - eqh + f64::abs(input_sample_r) * eqh;
            offset_r = offset_r.clamp(0.0, 1.0);
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - offset_r * eqh) + input_sample_r * (offset_r * eqh);
            input_sample_r -= self.iir_sample_ar;
            bridgerectifier = f64::abs(input_sample_r) + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_r;
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    + bridgerectifier * (1.57079633 + skew_r);
            } else {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    - bridgerectifier * (1.57079633 + skew_r);
            }
            self.iir_sample_cr =
                self.iir_sample_cr * (1.0 - offset_r * eqh) + input_sample_r * (offset_r * eqh);
            input_sample_r = self.iir_sample_cr;
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
            let mut offset_l: f64 = 1.0 - eql + f64::abs(input_sample_l) * eql;
            offset_l = offset_l.clamp(0.0, 1.0);
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - offset_l * eql) + input_sample_l * (offset_l * eql);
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
                self.iir_sample_bl * (1.0 - offset_l * eql) + input_sample_l * (offset_l * eql);
            input_sample_l -= self.iir_sample_bl * basscut;
            input_sample_r *= inputlevel_h;
            offset_r = (1.0 + offset_r) / 2.0;
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - offset_r * eqh) + input_sample_r * (offset_r * eqh);
            input_sample_r -= self.iir_sample_br;
            bridgerectifier = f64::abs(input_sample_r) + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_r;
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    + bridgerectifier * (1.57079633 + skew_r);
            } else {
                input_sample_r = input_sample_r * (-0.57079633 + skew_r)
                    - bridgerectifier * (1.57079633 + skew_r);
            }
            self.iir_sample_dr =
                self.iir_sample_dr * (1.0 - offset_r * eqh) + input_sample_r * (offset_r * eqh);
            input_sample_r = self.iir_sample_dr;
            if self.flip {
                self.odd_dr = self.odd_cr;
                self.odd_cr = self.odd_br;
                self.odd_br = self.odd_ar;
                self.odd_ar = input_sample_r;
                input_sample_r = (self.odd_ar + self.odd_br + self.odd_cr + self.odd_dr) / 4.0;
            } else {
                self.even_dr = self.even_cr;
                self.even_cr = self.even_br;
                self.even_br = self.even_ar;
                self.even_ar = input_sample_r;
                input_sample_r = (self.even_ar + self.even_br + self.even_cr + self.even_dr) / 4.0;
            }
            out_sample = self.fix_c.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_c.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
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
                self.iir_sample_cl * (1.0 - offset_l * eql) + input_sample_l * (offset_l * eql);
            input_sample_l -= self.iir_sample_cl * basscut;
            self.iir_sample_dl =
                self.iir_sample_dl * (1.0 - offset_l * eql) + input_sample_l * (offset_l * eql);
            input_sample_l = self.iir_sample_dl;
            input_sample_r *= inputlevel_h;
            bridgerectifier = f64::abs(input_sample_r) + skew_r;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * -0.57079633 + bridgerectifier * 1.57079633;
            } else {
                input_sample_r = input_sample_r * -0.57079633 - bridgerectifier * 1.57079633;
            }
            self.iir_sample_er = self.iir_sample_er * (1.0 - eqh) + input_sample_r * eqh;
            input_sample_r = self.iir_sample_er;
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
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
                self.iir_sample_el * (1.0 - offset_l * eql) + input_sample_l * (offset_l * eql);
            input_sample_l -= self.iir_sample_el * basscut;
            self.iir_sample_fl =
                self.iir_sample_fl * (1.0 - offset_l * eql) + input_sample_l * (offset_l * eql);
            input_sample_l = self.iir_sample_fl;
            input_sample_r = f64::sin(input_sample_r);
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel_l;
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
                self.iir_sample_gl * (1.0 - offset_l * eql) + input_sample_l * (offset_l * eql);
            input_sample_l = self.iir_sample_gl;
            self.iir_sample_hl =
                self.iir_sample_hl * (1.0 - offset_l * beq) + input_sample_l * (offset_l * beq);
            if self.count < 0 || self.count > 128 {
                self.count = 128;
            }
            let result_bl: f64;
            if self.flip {
                self.odd_l[(self.count + 128) as usize] = {
                    self.odd_l[self.count as usize] = self.iir_sample_hl;
                    self.odd_l[self.count as usize]
                };
                result_bl = self.odd_l[(self.count + down) as usize]
                    + self.odd_l[(self.count + side) as usize]
                    + self.odd_l[(self.count + diagonal) as usize];
            } else {
                self.even_l[(self.count + 128) as usize] = {
                    self.even_l[self.count as usize] = self.iir_sample_hl;
                    self.even_l[self.count as usize]
                };
                result_bl = self.even_l[(self.count + down) as usize]
                    + self.even_l[(self.count + side) as usize]
                    + self.even_l[(self.count + diagonal) as usize];
            }
            self.count -= 1;
            self.iir_sample_il =
                self.iir_sample_il * (1.0 - offset_l * beq) + result_bl * (offset_l * beq);
            input_sample_l += self.iir_sample_il * 0.0625;
            self.iir_sample_jl =
                self.iir_sample_jl * (1.0 - offset_l * beq) + input_sample_l * (offset_l * beq);
            input_sample_l += self.iir_sample_jl;
            input_sample_l = f64::sin(input_sample_l);
            out_sample = self.fix_f.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_f.right(input_sample_r);
            input_sample_r = out_sample;
            self.flip = !self.flip;
            if self.interpolation.advance() {
                let mut temp: f64 = (input_sample_l + self.smooth_cab_al) / 3.0;
                self.smooth_cab_al = input_sample_l;
                input_sample_l = temp;
                input_sample_l = self
                    .cabinet_l
                    .color(input_sample_l, 1.0, cabinets::BASS_AMP);
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                temp = (input_sample_r + self.smooth_cab_ar) / 3.0;
                self.smooth_cab_ar = input_sample_r;
                input_sample_r = temp;
                input_sample_r = self
                    .cabinet_r
                    .color(input_sample_r, 1.0, cabinets::SMALL_COMBO);
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                self.interpolation.push([input_sample_l, input_sample_r]);
            }
            [input_sample_l, input_sample_r] = self.interpolation.frame();
            input_sample_l = self
                .interpolation
                .smooth(input_sample_l, &mut self.smooth_l);
            input_sample_r = input_sample_l * 0.5 + input_sample_r * 0.5;
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = 0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9549925859 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.7058208 + self.last_sample_r * 0.2609148;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = -0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9549925859 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.7058208 + self.last_sample_r * 0.2609148;
            }
            self.intermediate_r[cycle_end as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = cycle_end;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            input_sample_l = input_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
