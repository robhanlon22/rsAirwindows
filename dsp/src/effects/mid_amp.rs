//! MidAmp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MidAmp",
    "rsmida",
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
        let mut inputlevel = f64::from(control_gain) * 3.0;
        let samplerate: f64 = sample_rate;
        let eq = f64::from(control_tone) / samplerate * 22050.0;
        let basstrim = f64::from(control_tone);
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let mut overallscale: f64 = 1.0;
        overallscale /= 44100.0;
        overallscale *= samplerate;
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let bleed: f64 = outputlevel / 6.0;
        let beq: f64 = bleed / samplerate * 44100.0;
        let mut side: i32 = (0.0006092985 * samplerate) as i32;
        if side > 126 {
            side = 126;
        }
        let down: i32 = side + 1;
        inputlevel = (inputlevel + inputlevel * basstrim) / 2.0;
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
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
            let mut offset_l: f64 = 1.0 - eq + f64::abs(input_sample_l) * eq;
            offset_l = offset_l.clamp(0.0, 1.0);
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l -= self.iir_sample_al * 0.8;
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
            input_sample_l -= self.iir_sample_cl * 0.6;
            skew_l /= 1.57079633;
            input_sample_r *= inputlevel;
            let mut offset_r: f64 = 1.0 - eq + f64::abs(input_sample_r) * eq;
            offset_r = offset_r.clamp(0.0, 1.0);
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r -= self.iir_sample_ar * 0.8;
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
            input_sample_r -= self.iir_sample_cr * 0.6;
            skew_r /= 1.57079633;
            out_sample = self.fix_c.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_c.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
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
            self.iir_sample_gl = self.iir_sample_gl * (1.0 - eq) + input_sample_l * eq;
            input_sample_l -= self.iir_sample_gl * 0.4;
            self.iir_sample_dl =
                self.iir_sample_dl * (1.0 - offset_l * eq) + input_sample_l * (offset_l * eq);
            input_sample_l = self.iir_sample_dl;
            skew_l /= 1.57079633;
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
            self.iir_sample_gr = self.iir_sample_gr * (1.0 - eq) + input_sample_r * eq;
            input_sample_r -= self.iir_sample_gr * 0.4;
            self.iir_sample_dr =
                self.iir_sample_dr * (1.0 - offset_r * eq) + input_sample_r * (offset_r * eq);
            input_sample_r = self.iir_sample_dr;
            skew_r /= 1.57079633;
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= inputlevel;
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
            self.iir_sample_el = self.iir_sample_el * (1.0 - eq) + input_sample_l * eq;
            input_sample_l = self.iir_sample_el;
            input_sample_r *= inputlevel;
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
            self.iir_sample_er = self.iir_sample_er * (1.0 - eq) + input_sample_r * eq;
            input_sample_r = self.iir_sample_er;
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            self.iir_sample_fl =
                self.iir_sample_fl * (1.0 - offset_l * beq) + input_sample_l * (offset_l * beq);
            self.iir_sample_fr =
                self.iir_sample_fr * (1.0 - offset_r * beq) + input_sample_r * (offset_r * beq);
            if self.count < 0 || self.count > 128 {
                self.count = 128;
            }
            let result_bl: f64;
            let result_br: f64;
            if self.flip {
                self.odd_l[(self.count + 128) as usize] = {
                    self.odd_l[self.count as usize] = self.iir_sample_fl;
                    self.odd_l[self.count as usize]
                };
                result_bl = self.odd_l[(self.count + down) as usize]
                    + self.odd_l[(self.count + side) as usize];
                self.odd_r[(self.count + 128) as usize] = {
                    self.odd_r[self.count as usize] = self.iir_sample_fr;
                    self.odd_r[self.count as usize]
                };
                result_br = self.odd_r[(self.count + down) as usize]
                    + self.odd_r[(self.count + side) as usize];
            } else {
                self.even_l[(self.count + 128) as usize] = {
                    self.even_l[self.count as usize] = self.iir_sample_fl;
                    self.even_l[self.count as usize]
                };
                result_bl = self.even_l[(self.count + down) as usize]
                    + self.even_l[(self.count + side) as usize];
                self.even_r[(self.count + 128) as usize] = {
                    self.even_r[self.count as usize] = self.iir_sample_fr;
                    self.even_r[self.count as usize]
                };
                result_br = self.even_r[(self.count + down) as usize]
                    + self.even_r[(self.count + side) as usize];
            }
            self.count -= 1;
            self.iir_sample_bl =
                self.iir_sample_bl * (1.0 - offset_l * beq) + result_bl * (offset_l * beq);
            input_sample_l += self.iir_sample_bl * bleed;
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - offset_r * beq) + result_br * (offset_r * beq);
            input_sample_r += self.iir_sample_br * bleed;
            self.iir_sample_hl =
                self.iir_sample_hl * (1.0 - offset_l * beq) + input_sample_l * (offset_l * beq);
            input_sample_l += self.iir_sample_hl;
            self.iir_sample_hr =
                self.iir_sample_hr * (1.0 - offset_r * beq) + input_sample_r * (offset_r * beq);
            input_sample_r += self.iir_sample_hr;
            input_sample_l = f64::sin(input_sample_l * outputlevel);
            let mut randy: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.047;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            input_sample_r = f64::sin(input_sample_r * outputlevel);
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.047;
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
                self.b_l[87] = self.b_l[86];
                self.b_l[86] = self.b_l[85];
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
                    * (1.3181968080140456 + 0.00362521700518292 * f64::abs(self.b_l[1]));
                input_sample_l += self.b_l[2]
                    * (1.3773828412612792 + 0.14134596126256205 * f64::abs(self.b_l[2]));
                input_sample_l += self.b_l[3]
                    * (1.0995763722531162 + 0.33199581815501555 * f64::abs(self.b_l[3]));
                input_sample_l +=
                    self.b_l[4] * (0.6202535889965626 + 0.3747604204208814 * f64::abs(self.b_l[4]));
                input_sample_l += self.b_l[5]
                    * (0.12926194402137478 + 0.2470265556840676 * f64::abs(self.b_l[5]));
                input_sample_l -=
                    self.b_l[6] * (0.289279850113676 - 0.13289168298307708 * f64::abs(self.b_l[6]));
                input_sample_l -= self.b_l[7]
                    * (0.5651814633903345 - 0.11026641793526121 * f64::abs(self.b_l[7]));
                input_sample_l -=
                    self.b_l[8] * (0.5984320069681507 - 0.1013990923215427 * f64::abs(self.b_l[8]));
                input_sample_l -= self.b_l[9]
                    * (0.45219971861789204 - 0.1331335525590316 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.3252049003233135 - 0.29009061730364216 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.2977313187244291 - 0.4530749535699667 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.31738895975218867 - 0.4319859195892892 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.33336150604703757 - 0.2424041285027403 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.3246163844204215 - 0.02779297492397464 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.2781282947378777 + 0.15565718905032455 * f64::abs(self.b_l[15]));
                input_sample_l -= self.b_l[16]
                    * (0.19413454458668097 + 0.320876935351886 * f64::abs(self.b_l[16]));
                input_sample_l -= self.b_l[17]
                    * (0.12378036344480114 + 0.3773657595679416 * f64::abs(self.b_l[17]));
                input_sample_l -= self.b_l[18]
                    * (0.12550494837257106 + 0.255938111427223 * f64::abs(self.b_l[18]));
                input_sample_l -= self.b_l[19]
                    * (0.17725736033713696 + 0.07708896413593636 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.2202369964770067 - 0.01600371273599124 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.21987645486953747 + 0.00973336938352798 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.15014276479707978 + 0.11602269600138954 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.0517652020307356 + 0.20383164255692698 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.04276687165294867 + 0.17785002166834518 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.15951546388137597 + 0.06748854885822464 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.30211952144352616 - 0.03440494237025149 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.36462803375134506 - 0.05874284362202409 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.3228396021937754 + 0.01189623197958362 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.1924517866335072 + 0.1108885838371299 * f64::abs(self.b_l[29]));
                input_sample_l += self.b_l[30]
                    * (0.0068158956334959 - 0.1631425096345766 * f64::abs(self.b_l[30]));
                input_sample_l += self.b_l[31]
                    * (0.20927798345622584 - 0.16952981620487462 * f64::abs(self.b_l[31]));
                input_sample_l += self.b_l[32]
                    * (0.25638846543430976 - 0.11462562122281153 * f64::abs(self.b_l[32]));
                input_sample_l += self.b_l[33]
                    * (0.04584495673888605 + 0.0466967122980419 * f64::abs(self.b_l[33]));
                input_sample_l -= self.b_l[34]
                    * (0.2522156197818766 - 0.1925075874170376 * f64::abs(self.b_l[34]));
                input_sample_l -= self.b_l[35]
                    * (0.35662801992424953 - 0.12244680002787561 * f64::abs(self.b_l[35]));
                input_sample_l -= self.b_l[36]
                    * (0.21498114329314663 + 0.12152120956991189 * f64::abs(self.b_l[36]));
                input_sample_l += self.b_l[37]
                    * (0.00968605571673376 - 0.3059781251285856 * f64::abs(self.b_l[37]));
                input_sample_l += self.b_l[38]
                    * (0.1802911987061462 - 0.3156938646857678 * f64::abs(self.b_l[38]));
                input_sample_l += self.b_l[39]
                    * (0.22744437185251629 - 0.18028438460422197 * f64::abs(self.b_l[39]));
                input_sample_l += self.b_l[40]
                    * (0.09725687638959078 + 0.05479918522830433 * f64::abs(self.b_l[40]));
                input_sample_l -= self.b_l[41]
                    * (0.17970389267353537 - 0.29222750363124067 * f64::abs(self.b_l[41]));
                input_sample_l -= self.b_l[42]
                    * (0.4237196970476302 - 0.34924957781842314 * f64::abs(self.b_l[42]));
                input_sample_l -= self.b_l[43]
                    * (0.43313266755788055 - 0.11503731970288061 * f64::abs(self.b_l[43]));
                input_sample_l -= self.b_l[44]
                    * (0.221781656278518 + 0.25002925550036226 * f64::abs(self.b_l[44]));
                input_sample_l -= self.b_l[45]
                    * (0.00410198176852576 + 0.43283281457037676 * f64::abs(self.b_l[45]));
                input_sample_l += self.b_l[46]
                    * (0.09072426344812032 - 0.35318250460706446 * f64::abs(self.b_l[46]));
                input_sample_l += self.b_l[47]
                    * (0.0840583918396514 - 0.16936391987143717 * f64::abs(self.b_l[47]));
                input_sample_l -= self.b_l[48]
                    * (0.01110419756114383 - 0.01247164991313877 * f64::abs(self.b_l[48]));
                input_sample_l -= self.b_l[49]
                    * (0.18593334646855278 - 0.14513260199423966 * f64::abs(self.b_l[49]));
                input_sample_l -= self.b_l[50]
                    * (0.33665010871497486 - 0.14456206192169668 * f64::abs(self.b_l[50]));
                input_sample_l -= self.b_l[51]
                    * (0.3264496849143938 + 0.01594380759082303 * f64::abs(self.b_l[51]));
                input_sample_l -= self.b_l[52]
                    * (0.1485543767948543 + 0.23555511219002742 * f64::abs(self.b_l[52]));
                input_sample_l += self.b_l[53]
                    * (0.05113019250820622 - 0.355566171265952 * f64::abs(self.b_l[53]));
                input_sample_l += self.b_l[54]
                    * (0.12915754942362243 - 0.285716718257503 * f64::abs(self.b_l[54]));
                input_sample_l += self.b_l[55]
                    * (0.07406865846069306 - 0.10543886479975995 * f64::abs(self.b_l[55]));
                input_sample_l -= self.b_l[56]
                    * (0.0366957381419398 - 0.03194267657582078 * f64::abs(self.b_l[56]));
                input_sample_l -= self.b_l[57]
                    * (0.13429103278009327 - 0.06145796486786051 * f64::abs(self.b_l[57]));
                input_sample_l -= self.b_l[58]
                    * (0.1788402174997464 - 0.00156626902982124 * f64::abs(self.b_l[58]));
                input_sample_l -= self.b_l[59]
                    * (0.1613821222517824 + 0.09402070836837134 * f64::abs(self.b_l[59]));
                input_sample_l -= self.b_l[60]
                    * (0.1086702824525752 + 0.15407963447815898 * f64::abs(self.b_l[60]));
                input_sample_l -= self.b_l[61]
                    * (0.06312416389213464 + 0.11241095544179526 * f64::abs(self.b_l[61]));
                input_sample_l -= self.b_l[62]
                    * (0.05826376574081994 - 0.03635253545701986 * f64::abs(self.b_l[62]));
                input_sample_l -= self.b_l[63]
                    * (0.07991631148258237 - 0.18041947557579863 * f64::abs(self.b_l[63]));
                input_sample_l -= self.b_l[64]
                    * (0.077773975325065 - 0.20817156738202205 * f64::abs(self.b_l[64]));
                input_sample_l -= self.b_l[65]
                    * (0.03812528734394271 - 0.13679963125162486 * f64::abs(self.b_l[65]));
                input_sample_l += self.b_l[66]
                    * (0.00204900323943951 + 0.04009000730101046 * f64::abs(self.b_l[66]));
                input_sample_l += self.b_l[67]
                    * (0.01779599498119764 - 0.04218637577942354 * f64::abs(self.b_l[67]));
                input_sample_l += self.b_l[68]
                    * (0.00950301949319113 - 0.07908911305044238 * f64::abs(self.b_l[68]));
                input_sample_l -= self.b_l[69]
                    * (0.04283600714814891 + 0.02716262334097985 * f64::abs(self.b_l[69]));
                input_sample_l -= self.b_l[70]
                    * (0.14478320837041933 - 0.08823515277628832 * f64::abs(self.b_l[70]));
                input_sample_l -= self.b_l[71]
                    * (0.23250267035795688 - 0.15334197814956568 * f64::abs(self.b_l[71]));
                input_sample_l -= self.b_l[72]
                    * (0.22369031446225857 - 0.08550989980799503 * f64::abs(self.b_l[72]));
                input_sample_l -= self.b_l[73]
                    * (0.11142757883989868 + 0.0832148292825966 * f64::abs(self.b_l[73]));
                input_sample_l += self.b_l[74]
                    * (0.02752318631713307 - 0.2525290609921297 * f64::abs(self.b_l[74]));
                input_sample_l += self.b_l[75]
                    * (0.1194002841472749 - 0.34358127205009553 * f64::abs(self.b_l[75]));
                input_sample_l += self.b_l[76]
                    * (0.12702057126698307 - 0.31808560130583663 * f64::abs(self.b_l[76]));
                input_sample_l += self.b_l[77]
                    * (0.03639067777025356 - 0.17970282734717846 * f64::abs(self.b_l[77]));
                input_sample_l -= self.b_l[78]
                    * (0.11389848143835518 + 0.00470616711331971 * f64::abs(self.b_l[78]));
                input_sample_l -= self.b_l[79]
                    * (0.2302407297937431 - 0.09772245468884058 * f64::abs(self.b_l[79]));
                input_sample_l -= self.b_l[80]
                    * (0.243890150611126 - 0.09600959885615798 * f64::abs(self.b_l[80]));
                input_sample_l -= self.b_l[81]
                    * (0.16680269075295703 - 0.05194978963662898 * f64::abs(self.b_l[81]));
                input_sample_l -= self.b_l[82]
                    * (0.05108041495077725 - 0.01796071525570735 * f64::abs(self.b_l[82]));
                input_sample_l += self.b_l[83]
                    * (0.06489835353859555 - 0.00808013770331126 * f64::abs(self.b_l[83]));
                input_sample_l += self.b_l[84]
                    * (0.15481511440233464 - 0.02674063848284838 * f64::abs(self.b_l[84]));
                input_sample_l += self.b_l[85]
                    * (0.18620867857907253 - 0.01786423699465214 * f64::abs(self.b_l[85]));
                input_sample_l += self.b_l[86]
                    * (0.13879832139055756 + 0.01584446839973597 * f64::abs(self.b_l[86]));
                input_sample_l += self.b_l[87]
                    * (0.04878235109120615 + 0.02962866516075816 * f64::abs(self.b_l[87]));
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
                self.b_r[87] = self.b_r[86];
                self.b_r[86] = self.b_r[85];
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
                    * (1.3181968080140456 + 0.00362521700518292 * f64::abs(self.b_r[1]));
                input_sample_r += self.b_r[2]
                    * (1.3773828412612792 + 0.14134596126256205 * f64::abs(self.b_r[2]));
                input_sample_r += self.b_r[3]
                    * (1.0995763722531162 + 0.33199581815501555 * f64::abs(self.b_r[3]));
                input_sample_r +=
                    self.b_r[4] * (0.6202535889965626 + 0.3747604204208814 * f64::abs(self.b_r[4]));
                input_sample_r += self.b_r[5]
                    * (0.12926194402137478 + 0.2470265556840676 * f64::abs(self.b_r[5]));
                input_sample_r -=
                    self.b_r[6] * (0.289279850113676 - 0.13289168298307708 * f64::abs(self.b_r[6]));
                input_sample_r -= self.b_r[7]
                    * (0.5651814633903345 - 0.11026641793526121 * f64::abs(self.b_r[7]));
                input_sample_r -=
                    self.b_r[8] * (0.5984320069681507 - 0.1013990923215427 * f64::abs(self.b_r[8]));
                input_sample_r -= self.b_r[9]
                    * (0.45219971861789204 - 0.1331335525590316 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.3252049003233135 - 0.29009061730364216 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.2977313187244291 - 0.4530749535699667 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.31738895975218867 - 0.4319859195892892 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.33336150604703757 - 0.2424041285027403 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.3246163844204215 - 0.02779297492397464 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.2781282947378777 + 0.15565718905032455 * f64::abs(self.b_r[15]));
                input_sample_r -= self.b_r[16]
                    * (0.19413454458668097 + 0.320876935351886 * f64::abs(self.b_r[16]));
                input_sample_r -= self.b_r[17]
                    * (0.12378036344480114 + 0.3773657595679416 * f64::abs(self.b_r[17]));
                input_sample_r -= self.b_r[18]
                    * (0.12550494837257106 + 0.255938111427223 * f64::abs(self.b_r[18]));
                input_sample_r -= self.b_r[19]
                    * (0.17725736033713696 + 0.07708896413593636 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.2202369964770067 - 0.01600371273599124 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.21987645486953747 + 0.00973336938352798 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.15014276479707978 + 0.11602269600138954 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.0517652020307356 + 0.20383164255692698 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.04276687165294867 + 0.17785002166834518 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.15951546388137597 + 0.06748854885822464 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.30211952144352616 - 0.03440494237025149 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.36462803375134506 - 0.05874284362202409 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.3228396021937754 + 0.01189623197958362 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.1924517866335072 + 0.1108885838371299 * f64::abs(self.b_r[29]));
                input_sample_r += self.b_r[30]
                    * (0.0068158956334959 - 0.1631425096345766 * f64::abs(self.b_r[30]));
                input_sample_r += self.b_r[31]
                    * (0.20927798345622584 - 0.16952981620487462 * f64::abs(self.b_r[31]));
                input_sample_r += self.b_r[32]
                    * (0.25638846543430976 - 0.11462562122281153 * f64::abs(self.b_r[32]));
                input_sample_r += self.b_r[33]
                    * (0.04584495673888605 + 0.0466967122980419 * f64::abs(self.b_r[33]));
                input_sample_r -= self.b_r[34]
                    * (0.2522156197818766 - 0.1925075874170376 * f64::abs(self.b_r[34]));
                input_sample_r -= self.b_r[35]
                    * (0.35662801992424953 - 0.12244680002787561 * f64::abs(self.b_r[35]));
                input_sample_r -= self.b_r[36]
                    * (0.21498114329314663 + 0.12152120956991189 * f64::abs(self.b_r[36]));
                input_sample_r += self.b_r[37]
                    * (0.00968605571673376 - 0.3059781251285856 * f64::abs(self.b_r[37]));
                input_sample_r += self.b_r[38]
                    * (0.1802911987061462 - 0.3156938646857678 * f64::abs(self.b_r[38]));
                input_sample_r += self.b_r[39]
                    * (0.22744437185251629 - 0.18028438460422197 * f64::abs(self.b_r[39]));
                input_sample_r += self.b_r[40]
                    * (0.09725687638959078 + 0.05479918522830433 * f64::abs(self.b_r[40]));
                input_sample_r -= self.b_r[41]
                    * (0.17970389267353537 - 0.29222750363124067 * f64::abs(self.b_r[41]));
                input_sample_r -= self.b_r[42]
                    * (0.4237196970476302 - 0.34924957781842314 * f64::abs(self.b_r[42]));
                input_sample_r -= self.b_r[43]
                    * (0.43313266755788055 - 0.11503731970288061 * f64::abs(self.b_r[43]));
                input_sample_r -= self.b_r[44]
                    * (0.221781656278518 + 0.25002925550036226 * f64::abs(self.b_r[44]));
                input_sample_r -= self.b_r[45]
                    * (0.00410198176852576 + 0.43283281457037676 * f64::abs(self.b_r[45]));
                input_sample_r += self.b_r[46]
                    * (0.09072426344812032 - 0.35318250460706446 * f64::abs(self.b_r[46]));
                input_sample_r += self.b_r[47]
                    * (0.0840583918396514 - 0.16936391987143717 * f64::abs(self.b_r[47]));
                input_sample_r -= self.b_r[48]
                    * (0.01110419756114383 - 0.01247164991313877 * f64::abs(self.b_r[48]));
                input_sample_r -= self.b_r[49]
                    * (0.18593334646855278 - 0.14513260199423966 * f64::abs(self.b_r[49]));
                input_sample_r -= self.b_r[50]
                    * (0.33665010871497486 - 0.14456206192169668 * f64::abs(self.b_r[50]));
                input_sample_r -= self.b_r[51]
                    * (0.3264496849143938 + 0.01594380759082303 * f64::abs(self.b_r[51]));
                input_sample_r -= self.b_r[52]
                    * (0.1485543767948543 + 0.23555511219002742 * f64::abs(self.b_r[52]));
                input_sample_r += self.b_r[53]
                    * (0.05113019250820622 - 0.355566171265952 * f64::abs(self.b_r[53]));
                input_sample_r += self.b_r[54]
                    * (0.12915754942362243 - 0.285716718257503 * f64::abs(self.b_r[54]));
                input_sample_r += self.b_r[55]
                    * (0.07406865846069306 - 0.10543886479975995 * f64::abs(self.b_r[55]));
                input_sample_r -= self.b_r[56]
                    * (0.0366957381419398 - 0.03194267657582078 * f64::abs(self.b_r[56]));
                input_sample_r -= self.b_r[57]
                    * (0.13429103278009327 - 0.06145796486786051 * f64::abs(self.b_r[57]));
                input_sample_r -= self.b_r[58]
                    * (0.1788402174997464 - 0.00156626902982124 * f64::abs(self.b_r[58]));
                input_sample_r -= self.b_r[59]
                    * (0.1613821222517824 + 0.09402070836837134 * f64::abs(self.b_r[59]));
                input_sample_r -= self.b_r[60]
                    * (0.1086702824525752 + 0.15407963447815898 * f64::abs(self.b_r[60]));
                input_sample_r -= self.b_r[61]
                    * (0.06312416389213464 + 0.11241095544179526 * f64::abs(self.b_r[61]));
                input_sample_r -= self.b_r[62]
                    * (0.05826376574081994 - 0.03635253545701986 * f64::abs(self.b_r[62]));
                input_sample_r -= self.b_r[63]
                    * (0.07991631148258237 - 0.18041947557579863 * f64::abs(self.b_r[63]));
                input_sample_r -= self.b_r[64]
                    * (0.077773975325065 - 0.20817156738202205 * f64::abs(self.b_r[64]));
                input_sample_r -= self.b_r[65]
                    * (0.03812528734394271 - 0.13679963125162486 * f64::abs(self.b_r[65]));
                input_sample_r += self.b_r[66]
                    * (0.00204900323943951 + 0.04009000730101046 * f64::abs(self.b_r[66]));
                input_sample_r += self.b_r[67]
                    * (0.01779599498119764 - 0.04218637577942354 * f64::abs(self.b_r[67]));
                input_sample_r += self.b_r[68]
                    * (0.00950301949319113 - 0.07908911305044238 * f64::abs(self.b_r[68]));
                input_sample_r -= self.b_r[69]
                    * (0.04283600714814891 + 0.02716262334097985 * f64::abs(self.b_r[69]));
                input_sample_r -= self.b_r[70]
                    * (0.14478320837041933 - 0.08823515277628832 * f64::abs(self.b_r[70]));
                input_sample_r -= self.b_r[71]
                    * (0.23250267035795688 - 0.15334197814956568 * f64::abs(self.b_r[71]));
                input_sample_r -= self.b_r[72]
                    * (0.22369031446225857 - 0.08550989980799503 * f64::abs(self.b_r[72]));
                input_sample_r -= self.b_r[73]
                    * (0.11142757883989868 + 0.0832148292825966 * f64::abs(self.b_r[73]));
                input_sample_r += self.b_r[74]
                    * (0.02752318631713307 - 0.2525290609921297 * f64::abs(self.b_r[74]));
                input_sample_r += self.b_r[75]
                    * (0.1194002841472749 - 0.34358127205009553 * f64::abs(self.b_r[75]));
                input_sample_r += self.b_r[76]
                    * (0.12702057126698307 - 0.31808560130583663 * f64::abs(self.b_r[76]));
                input_sample_r += self.b_r[77]
                    * (0.03639067777025356 - 0.17970282734717846 * f64::abs(self.b_r[77]));
                input_sample_r -= self.b_r[78]
                    * (0.11389848143835518 + 0.00470616711331971 * f64::abs(self.b_r[78]));
                input_sample_r -= self.b_r[79]
                    * (0.2302407297937431 - 0.09772245468884058 * f64::abs(self.b_r[79]));
                input_sample_r -= self.b_r[80]
                    * (0.243890150611126 - 0.09600959885615798 * f64::abs(self.b_r[80]));
                input_sample_r -= self.b_r[81]
                    * (0.16680269075295703 - 0.05194978963662898 * f64::abs(self.b_r[81]));
                input_sample_r -= self.b_r[82]
                    * (0.05108041495077725 - 0.01796071525570735 * f64::abs(self.b_r[82]));
                input_sample_r += self.b_r[83]
                    * (0.06489835353859555 - 0.00808013770331126 * f64::abs(self.b_r[83]));
                input_sample_r += self.b_r[84]
                    * (0.15481511440233464 - 0.02674063848284838 * f64::abs(self.b_r[84]));
                input_sample_r += self.b_r[85]
                    * (0.18620867857907253 - 0.01786423699465214 * f64::abs(self.b_r[85]));
                input_sample_r += self.b_r[86]
                    * (0.13879832139055756 + 0.01584446839973597 * f64::abs(self.b_r[86]));
                input_sample_r += self.b_r[87]
                    * (0.04878235109120615 + 0.02962866516075816 * f64::abs(self.b_r[87]));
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
