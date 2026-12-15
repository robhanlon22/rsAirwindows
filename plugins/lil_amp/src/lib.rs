//! LilAmp · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::convolution::{History, cabinets};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, math, noise, resample};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "LilAmp",
    "rslila",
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
    odd_al: f64,
    odd_bl: f64,
    odd_cl: f64,
    odd_dl: f64,
    even_al: f64,
    even_bl: f64,
    even_cl: f64,
    even_dl: f64,
    last_sample_r: f64,
    store_sample_r: f64,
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
    flip: bool,
    cabinet_l: History<{ cabinets::SMALL_COMBO.len() }>,
    last_cab_sample_l: f64,
    smooth_cab_al: f64,
    smooth_cab_bl: f64,
    cabinet_r: History<{ cabinets::SMALL_COMBO.len() }>,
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
            last_sample_l: 0.0,
            store_sample_l: 0.0,
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_cl: 0.0,
            iir_sample_dl: 0.0,
            iir_sample_el: 0.0,
            odd_al: 0.0,
            odd_bl: 0.0,
            odd_cl: 0.0,
            odd_dl: 0.0,
            even_al: 0.0,
            even_bl: 0.0,
            even_cl: 0.0,
            even_dl: 0.0,
            last_sample_r: 0.0,
            store_sample_r: 0.0,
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
            flip: false,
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
        let inputlevel = f64::from(control_gain) * 6.0;
        let eq: f64 = f64::from(control_tone / sample_rate as f32 * 22050.0f32);
        let basstrim = f64::from(control_tone);
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let overallscale = math::scale(sample_rate);
        self.interpolation.configure(overallscale);
        let skewlevel = f64::powf(basstrim, 2.0) * outputlevel;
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
            skew_l *= skewlevel;
            input_sample_l *= basstrim;
            input_sample_l *= inputlevel;
            let mut offset_l: f64 = 1.0 - eq + f64::abs(input_sample_l) * eq;
            offset_l = offset_l.clamp(0.0, 1.0);
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l -= self.iir_sample_al;
            bridgerectifier = f64::abs(input_sample_l) + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_l;
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    + bridgerectifier * (1.57079633 + skew_l);
            } else {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    - bridgerectifier * (1.57079633 + skew_l);
            }
            self.iir_sample_cl =
                self.iir_sample_cl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l = self.iir_sample_cl;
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
            skew_r *= skewlevel;
            input_sample_r *= basstrim;
            input_sample_r *= inputlevel;
            let mut offset_r: f64 = 1.0 - eq + f64::abs(input_sample_r) * eq;
            offset_r = offset_r.clamp(0.0, 1.0);
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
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
                self.iir_sample_cr * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r = self.iir_sample_cr;
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
            offset_l = (1.0 + offset_l) / 2.0;
            self.iir_sample_bl =
                self.iir_sample_bl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l -= self.iir_sample_bl;
            bridgerectifier = f64::abs(input_sample_l) + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633 + skew_l;
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    + bridgerectifier * (1.57079633 + skew_l);
            } else {
                input_sample_l = input_sample_l * (-0.57079633 + skew_l)
                    - bridgerectifier * (1.57079633 + skew_l);
            }
            self.iir_sample_dl =
                self.iir_sample_dl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l = self.iir_sample_dl;
            input_sample_r *= inputlevel;
            offset_r = (1.0 + offset_r) / 2.0;
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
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
                self.iir_sample_dr * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r = self.iir_sample_dr;
            if self.flip {
                self.odd_dl = self.odd_cl;
                self.odd_cl = self.odd_bl;
                self.odd_bl = self.odd_al;
                self.odd_al = input_sample_l;
                input_sample_l = (self.odd_al + self.odd_bl + self.odd_cl + self.odd_dl) / 4.0;
                self.odd_dr = self.odd_cr;
                self.odd_cr = self.odd_br;
                self.odd_br = self.odd_ar;
                self.odd_ar = input_sample_r;
                input_sample_r = (self.odd_ar + self.odd_br + self.odd_cr + self.odd_dr) / 4.0;
            } else {
                self.even_dl = self.even_cl;
                self.even_cl = self.even_bl;
                self.even_bl = self.even_al;
                self.even_al = input_sample_l;
                input_sample_l = (self.even_al + self.even_bl + self.even_cl + self.even_dl) / 4.0;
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
            input_sample_l *= inputlevel;
            bridgerectifier = f64::abs(input_sample_l) + skew_l;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * -0.57079633 + bridgerectifier * 1.57079633;
            } else {
                input_sample_l = input_sample_l * -0.57079633 - bridgerectifier * 1.57079633;
            }
            self.iir_sample_el = self.iir_sample_el * (1.0 - eq) + input_sample_l * eq;
            input_sample_l = self.iir_sample_el;
            input_sample_r *= inputlevel;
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
            self.iir_sample_er = self.iir_sample_er * (1.0 - eq) + input_sample_r * eq;
            input_sample_r = self.iir_sample_er;
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = f64::sin(input_sample_l * outputlevel);
            input_sample_r = f64::sin(input_sample_r * outputlevel);
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            let mut randy: f64 = f64::from(self.noise.left) / noise::UINT_MAX * 0.034;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / noise::UINT_MAX * 0.034;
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
            if self.interpolation.advance() {
                let mut temp: f64 = (input_sample_l + self.smooth_cab_al) / 3.0;
                self.smooth_cab_al = input_sample_l;
                input_sample_l = temp;
                input_sample_l = self
                    .cabinet_l
                    .color(input_sample_l, 1.0, cabinets::SMALL_COMBO);
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                randy = f64::from(self.noise.left) / noise::UINT_MAX * 0.085;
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
                    .color(input_sample_r, 1.0, cabinets::SMALL_COMBO);
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                randy = f64::from(self.noise.right) / noise::UINT_MAX * 0.085;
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
