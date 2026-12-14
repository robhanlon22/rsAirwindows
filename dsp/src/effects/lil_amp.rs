//! LilAmp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
        let inputlevel = f64::from(control_gain) * 6.0;
        let eq: f64 = f64::from(control_tone / sample_rate as f32 * 22050.0f32);
        let basstrim = f64::from(control_tone);
        let outputlevel = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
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
            let mut randy: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.034;
            input_sample_l =
                (input_sample_l * (1.0 - randy) + self.store_sample_l * randy) * outputlevel;
            self.store_sample_l = input_sample_l;
            randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.034;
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
                    self.b_l[1] * (1.4213307061985523 - 0.182709038131045 * f64::abs(self.b_l[1]));
                input_sample_l += self.b_l[2]
                    * (1.4720968617187382 - 0.27954009590498585 * f64::abs(self.b_l[2]));
                input_sample_l +=
                    self.b_l[3] * (1.346480113312653 - 0.4717834355630196 * f64::abs(self.b_l[3]));
                input_sample_l += self.b_l[4]
                    * (0.8213380403612458 - 0.41060189990353935 * f64::abs(self.b_l[4]));
                input_sample_l +=
                    self.b_l[5] * (0.216280571204669 - 0.26062442734317454 * f64::abs(self.b_l[5]));
                input_sample_l -= self.b_l[6]
                    * (0.3030671608287788 + 0.10067648425439185 * f64::abs(self.b_l[6]));
                input_sample_l -= self.b_l[7]
                    * (0.6948431317853188 - 0.09655574841702286 * f64::abs(self.b_l[7]));
                input_sample_l -= self.b_l[8]
                    * (0.8832082235698083 - 0.26501644327144314 * f64::abs(self.b_l[8]));
                input_sample_l -= self.b_l[9]
                    * (0.8132614702942372 - 0.31115926837054075 * f64::abs(self.b_l[9]));
                input_sample_l -= self.b_l[10]
                    * (0.5672875904906922 - 0.23304233545561287 * f64::abs(self.b_l[10]));
                input_sample_l -= self.b_l[11]
                    * (0.33340326645198737 - 0.1236136138824018 * f64::abs(self.b_l[11]));
                input_sample_l -= self.b_l[12]
                    * (0.20280263733605616 - 0.03531960962500105 * f64::abs(self.b_l[12]));
                input_sample_l -= self.b_l[13]
                    * (0.15864533788751345 + 0.00355160825317868 * f64::abs(self.b_l[13]));
                input_sample_l -= self.b_l[14]
                    * (0.1254476748055512 + 0.019790104231765 * f64::abs(self.b_l[14]));
                input_sample_l -= self.b_l[15]
                    * (0.06666788902658917 + 0.00188830739903378 * f64::abs(self.b_l[15]));
                input_sample_l += self.b_l[16]
                    * (0.02977793355081072 + 0.02304216615605394 * f64::abs(self.b_l[16]));
                input_sample_l += self.b_l[17]
                    * (0.12821526330916558 + 0.026362383767778 * f64::abs(self.b_l[17]));
                input_sample_l += self.b_l[18]
                    * (0.19933812710210136 - 0.02932657234709721 * f64::abs(self.b_l[18]));
                input_sample_l += self.b_l[19]
                    * (0.18346460191225772 - 0.1285958195508063 * f64::abs(self.b_l[19]));
                input_sample_l -= self.b_l[20]
                    * (0.00088697526755385 + 0.15855257539277415 * f64::abs(self.b_l[20]));
                input_sample_l -= self.b_l[21]
                    * (0.2890428671209676 + 0.06226286786982616 * f64::abs(self.b_l[21]));
                input_sample_l -= self.b_l[22]
                    * (0.49133546282552537 - 0.06512851581813534 * f64::abs(self.b_l[22]));
                input_sample_l -= self.b_l[23]
                    * (0.5290801303076305 - 0.13606992188523465 * f64::abs(self.b_l[23]));
                input_sample_l -= self.b_l[24]
                    * (0.45897241332311706 - 0.15527194946346906 * f64::abs(self.b_l[24]));
                input_sample_l -= self.b_l[25]
                    * (0.3553593862992435 - 0.1363477194170344 * f64::abs(self.b_l[25]));
                input_sample_l -= self.b_l[26]
                    * (0.26185269405237693 - 0.08736651482771546 * f64::abs(self.b_l[26]));
                input_sample_l -= self.b_l[27]
                    * (0.19997351944186473 - 0.01714565029656306 * f64::abs(self.b_l[27]));
                input_sample_l -= self.b_l[28]
                    * (0.18894054145105646 + 0.0455761270574005 * f64::abs(self.b_l[28]));
                input_sample_l -= self.b_l[29]
                    * (0.24043993691153928 + 0.05267500387081067 * f64::abs(self.b_l[29]));
                input_sample_l -= self.b_l[30]
                    * (0.2919185287382267 + 0.01922151122971644 * f64::abs(self.b_l[30]));
                input_sample_l -= self.b_l[31]
                    * (0.2939978343058776 - 0.02238952856106585 * f64::abs(self.b_l[31]));
                input_sample_l -= self.b_l[32]
                    * (0.2666221915529416 - 0.07760819463416335 * f64::abs(self.b_l[32]));
                input_sample_l -= self.b_l[33]
                    * (0.2088120666712222 - 0.1193001735447964 * f64::abs(self.b_l[33]));
                input_sample_l -= self.b_l[34]
                    * (0.12916658879944876 - 0.11798638949823513 * f64::abs(self.b_l[34]));
                input_sample_l -= self.b_l[35]
                    * (0.07678815166012012 - 0.06826864734598684 * f64::abs(self.b_l[35]));
                input_sample_l -= self.b_l[36]
                    * (0.08568505484529348 - 0.00510459741104792 * f64::abs(self.b_l[36]));
                input_sample_l -= self.b_l[37]
                    * (0.13613615872486634 + 0.02288223583971244 * f64::abs(self.b_l[37]));
                input_sample_l -= self.b_l[38]
                    * (0.17426657494209266 + 0.0272373722029644 * f64::abs(self.b_l[38]));
                input_sample_l -= self.b_l[39]
                    * (0.1734361926100903 + 0.01412920547179825 * f64::abs(self.b_l[39]));
                input_sample_l -= self.b_l[40]
                    * (0.14548368977428555 - 0.02640418940455951 * f64::abs(self.b_l[40]));
                input_sample_l -= self.b_l[41]
                    * (0.10485295885802372 - 0.06334665781931498 * f64::abs(self.b_l[41]));
                input_sample_l -= self.b_l[42]
                    * (0.06632268974717079 - 0.05960343688612868 * f64::abs(self.b_l[42]));
                input_sample_l -= self.b_l[43]
                    * (0.0691569203988204 - 0.03541337869596061 * f64::abs(self.b_l[43]));
                input_sample_l -= self.b_l[44]
                    * (0.11889611687783583 - 0.02250608307287119 * f64::abs(self.b_l[44]));
                input_sample_l -= self.b_l[45]
                    * (0.14598456370320673 + 0.00280345943128246 * f64::abs(self.b_l[45]));
                input_sample_l -= self.b_l[46]
                    * (0.12312084125613143 + 0.04947283933434576 * f64::abs(self.b_l[46]));
                input_sample_l -= self.b_l[47]
                    * (0.11379940289994711 + 0.06590080966570636 * f64::abs(self.b_l[47]));
                input_sample_l -= self.b_l[48]
                    * (0.12963290754003182 + 0.02597647654256477 * f64::abs(self.b_l[48]));
                input_sample_l -= self.b_l[49]
                    * (0.12723837402978638 - 0.04942071966927938 * f64::abs(self.b_l[49]));
                input_sample_l -= self.b_l[50]
                    * (0.09185015882996231 - 0.10420810015956679 * f64::abs(self.b_l[50]));
                input_sample_l -= self.b_l[51]
                    * (0.04011592913036545 - 0.10234174227772008 * f64::abs(self.b_l[51]));
                input_sample_l += self.b_l[52]
                    * (0.00992597785057113 + 0.05674042373836896 * f64::abs(self.b_l[52]));
                input_sample_l += self.b_l[53]
                    * (0.04921452178306781 - 0.0022269886711108 * f64::abs(self.b_l[53]));
                input_sample_l += self.b_l[54]
                    * (0.06096504883783566 - 0.04040426549982253 * f64::abs(self.b_l[54]));
                input_sample_l += self.b_l[55]
                    * (0.041135307187242 - 0.0419014359304996 * f64::abs(self.b_l[55]));
                input_sample_l += self.b_l[56]
                    * (0.0129269901765465 - 0.01121994018532499 * f64::abs(self.b_l[56]));
                input_sample_l -= self.b_l[57]
                    * (0.0043712313243187 - 0.02482497612289103 * f64::abs(self.b_l[57]));
                input_sample_l -= self.b_l[58]
                    * (0.02090571264211918 - 0.03732746039260295 * f64::abs(self.b_l[58]));
                input_sample_l -= self.b_l[59]
                    * (0.04749751678612051 - 0.02960060937328099 * f64::abs(self.b_l[59]));
                input_sample_l -= self.b_l[60]
                    * (0.07675095194206227 - 0.02241927084099648 * f64::abs(self.b_l[60]));
                input_sample_l -= self.b_l[61]
                    * (0.08879414028581609 - 0.01144281133042115 * f64::abs(self.b_l[61]));
                input_sample_l -= self.b_l[62]
                    * (0.0737885497499953 + 0.02518742701599147 * f64::abs(self.b_l[62]));
                input_sample_l -= self.b_l[63]
                    * (0.04677309194488959 + 0.08984657372223502 * f64::abs(self.b_l[63]));
                input_sample_l -= self.b_l[64]
                    * (0.02911874044176449 + 0.14202665940555093 * f64::abs(self.b_l[64]));
                input_sample_l -= self.b_l[65]
                    * (0.02103564720234969 + 0.14640411976171003 * f64::abs(self.b_l[65]));
                input_sample_l -= self.b_l[66]
                    * (0.0194062642910194 + 0.10867274382865903 * f64::abs(self.b_l[66]));
                input_sample_l -= self.b_l[67]
                    * (0.03965401793931531 + 0.04775225375522835 * f64::abs(self.b_l[67]));
                input_sample_l -= self.b_l[68]
                    * (0.08102486457314527 - 0.03204447425666343 * f64::abs(self.b_l[68]));
                input_sample_l -= self.b_l[69]
                    * (0.11794849372825778 - 0.1275566738269679 * f64::abs(self.b_l[69]));
                input_sample_l -= self.b_l[70]
                    * (0.11946469076758266 - 0.20151394599125422 * f64::abs(self.b_l[70]));
                input_sample_l -= self.b_l[71]
                    * (0.07404630324668053 - 0.21300634351769704 * f64::abs(self.b_l[71]));
                input_sample_l -= self.b_l[72]
                    * (0.00477584437144086 - 0.16864707684978708 * f64::abs(self.b_l[72]));
                input_sample_l += self.b_l[73]
                    * (0.0592482201437722 + 0.0939465144510945 * f64::abs(self.b_l[73]));
                input_sample_l += self.b_l[74]
                    * (0.1006098990745737 + 0.00419196431884887 * f64::abs(self.b_l[74]));
                input_sample_l += self.b_l[75]
                    * (0.10817907203844988 - 0.07459664480796091 * f64::abs(self.b_l[75]));
                input_sample_l += self.b_l[76]
                    * (0.08701102204768002 - 0.1112947743763056 * f64::abs(self.b_l[76]));
                input_sample_l += self.b_l[77]
                    * (0.05673785623180162 - 0.10638640242375266 * f64::abs(self.b_l[77]));
                input_sample_l += self.b_l[78]
                    * (0.02944190197442081 - 0.08499792583420167 * f64::abs(self.b_l[78]));
                input_sample_l += self.b_l[79]
                    * (0.01570145445652971 - 0.0619045684346532 * f64::abs(self.b_l[79]));
                input_sample_l += self.b_l[80]
                    * (0.02770233032476748 - 0.0457371313686548 * f64::abs(self.b_l[80]));
                input_sample_l += self.b_l[81]
                    * (0.0541716045917536 - 0.03965651064634598 * f64::abs(self.b_l[81]));
                input_sample_l += self.b_l[82]
                    * (0.06080831637644498 - 0.02909500789113911 * f64::abs(self.b_l[82]));
                temp = (input_sample_l + self.smooth_cab_bl) / 3.0;
                self.smooth_cab_bl = input_sample_l;
                input_sample_l = temp / 4.0;
                randy = f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.085;
                dry_sample_l = ((input_sample_l * (1.0 - randy) + self.last_cab_sample_l * randy)
                    * wet
                    + dry_sample_l * (1.0 - wet))
                    * outputlevel;
                self.last_cab_sample_l = input_sample_l;
                input_sample_l = dry_sample_l;
                temp = (input_sample_r + self.smooth_cab_ar) / 3.0;
                self.smooth_cab_ar = input_sample_r;
                input_sample_r = temp;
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
                    self.b_r[1] * (1.4213307061985523 - 0.182709038131045 * f64::abs(self.b_r[1]));
                input_sample_r += self.b_r[2]
                    * (1.4720968617187382 - 0.27954009590498585 * f64::abs(self.b_r[2]));
                input_sample_r +=
                    self.b_r[3] * (1.346480113312653 - 0.4717834355630196 * f64::abs(self.b_r[3]));
                input_sample_r += self.b_r[4]
                    * (0.8213380403612458 - 0.41060189990353935 * f64::abs(self.b_r[4]));
                input_sample_r +=
                    self.b_r[5] * (0.216280571204669 - 0.26062442734317454 * f64::abs(self.b_r[5]));
                input_sample_r -= self.b_r[6]
                    * (0.3030671608287788 + 0.10067648425439185 * f64::abs(self.b_r[6]));
                input_sample_r -= self.b_r[7]
                    * (0.6948431317853188 - 0.09655574841702286 * f64::abs(self.b_r[7]));
                input_sample_r -= self.b_r[8]
                    * (0.8832082235698083 - 0.26501644327144314 * f64::abs(self.b_r[8]));
                input_sample_r -= self.b_r[9]
                    * (0.8132614702942372 - 0.31115926837054075 * f64::abs(self.b_r[9]));
                input_sample_r -= self.b_r[10]
                    * (0.5672875904906922 - 0.23304233545561287 * f64::abs(self.b_r[10]));
                input_sample_r -= self.b_r[11]
                    * (0.33340326645198737 - 0.1236136138824018 * f64::abs(self.b_r[11]));
                input_sample_r -= self.b_r[12]
                    * (0.20280263733605616 - 0.03531960962500105 * f64::abs(self.b_r[12]));
                input_sample_r -= self.b_r[13]
                    * (0.15864533788751345 + 0.00355160825317868 * f64::abs(self.b_r[13]));
                input_sample_r -= self.b_r[14]
                    * (0.1254476748055512 + 0.019790104231765 * f64::abs(self.b_r[14]));
                input_sample_r -= self.b_r[15]
                    * (0.06666788902658917 + 0.00188830739903378 * f64::abs(self.b_r[15]));
                input_sample_r += self.b_r[16]
                    * (0.02977793355081072 + 0.02304216615605394 * f64::abs(self.b_r[16]));
                input_sample_r += self.b_r[17]
                    * (0.12821526330916558 + 0.026362383767778 * f64::abs(self.b_r[17]));
                input_sample_r += self.b_r[18]
                    * (0.19933812710210136 - 0.02932657234709721 * f64::abs(self.b_r[18]));
                input_sample_r += self.b_r[19]
                    * (0.18346460191225772 - 0.1285958195508063 * f64::abs(self.b_r[19]));
                input_sample_r -= self.b_r[20]
                    * (0.00088697526755385 + 0.15855257539277415 * f64::abs(self.b_r[20]));
                input_sample_r -= self.b_r[21]
                    * (0.2890428671209676 + 0.06226286786982616 * f64::abs(self.b_r[21]));
                input_sample_r -= self.b_r[22]
                    * (0.49133546282552537 - 0.06512851581813534 * f64::abs(self.b_r[22]));
                input_sample_r -= self.b_r[23]
                    * (0.5290801303076305 - 0.13606992188523465 * f64::abs(self.b_r[23]));
                input_sample_r -= self.b_r[24]
                    * (0.45897241332311706 - 0.15527194946346906 * f64::abs(self.b_r[24]));
                input_sample_r -= self.b_r[25]
                    * (0.3553593862992435 - 0.1363477194170344 * f64::abs(self.b_r[25]));
                input_sample_r -= self.b_r[26]
                    * (0.26185269405237693 - 0.08736651482771546 * f64::abs(self.b_r[26]));
                input_sample_r -= self.b_r[27]
                    * (0.19997351944186473 - 0.01714565029656306 * f64::abs(self.b_r[27]));
                input_sample_r -= self.b_r[28]
                    * (0.18894054145105646 + 0.0455761270574005 * f64::abs(self.b_r[28]));
                input_sample_r -= self.b_r[29]
                    * (0.24043993691153928 + 0.05267500387081067 * f64::abs(self.b_r[29]));
                input_sample_r -= self.b_r[30]
                    * (0.2919185287382267 + 0.01922151122971644 * f64::abs(self.b_r[30]));
                input_sample_r -= self.b_r[31]
                    * (0.2939978343058776 - 0.02238952856106585 * f64::abs(self.b_r[31]));
                input_sample_r -= self.b_r[32]
                    * (0.2666221915529416 - 0.07760819463416335 * f64::abs(self.b_r[32]));
                input_sample_r -= self.b_r[33]
                    * (0.2088120666712222 - 0.1193001735447964 * f64::abs(self.b_r[33]));
                input_sample_r -= self.b_r[34]
                    * (0.12916658879944876 - 0.11798638949823513 * f64::abs(self.b_r[34]));
                input_sample_r -= self.b_r[35]
                    * (0.07678815166012012 - 0.06826864734598684 * f64::abs(self.b_r[35]));
                input_sample_r -= self.b_r[36]
                    * (0.08568505484529348 - 0.00510459741104792 * f64::abs(self.b_r[36]));
                input_sample_r -= self.b_r[37]
                    * (0.13613615872486634 + 0.02288223583971244 * f64::abs(self.b_r[37]));
                input_sample_r -= self.b_r[38]
                    * (0.17426657494209266 + 0.0272373722029644 * f64::abs(self.b_r[38]));
                input_sample_r -= self.b_r[39]
                    * (0.1734361926100903 + 0.01412920547179825 * f64::abs(self.b_r[39]));
                input_sample_r -= self.b_r[40]
                    * (0.14548368977428555 - 0.02640418940455951 * f64::abs(self.b_r[40]));
                input_sample_r -= self.b_r[41]
                    * (0.10485295885802372 - 0.06334665781931498 * f64::abs(self.b_r[41]));
                input_sample_r -= self.b_r[42]
                    * (0.06632268974717079 - 0.05960343688612868 * f64::abs(self.b_r[42]));
                input_sample_r -= self.b_r[43]
                    * (0.0691569203988204 - 0.03541337869596061 * f64::abs(self.b_r[43]));
                input_sample_r -= self.b_r[44]
                    * (0.11889611687783583 - 0.02250608307287119 * f64::abs(self.b_r[44]));
                input_sample_r -= self.b_r[45]
                    * (0.14598456370320673 + 0.00280345943128246 * f64::abs(self.b_r[45]));
                input_sample_r -= self.b_r[46]
                    * (0.12312084125613143 + 0.04947283933434576 * f64::abs(self.b_r[46]));
                input_sample_r -= self.b_r[47]
                    * (0.11379940289994711 + 0.06590080966570636 * f64::abs(self.b_r[47]));
                input_sample_r -= self.b_r[48]
                    * (0.12963290754003182 + 0.02597647654256477 * f64::abs(self.b_r[48]));
                input_sample_r -= self.b_r[49]
                    * (0.12723837402978638 - 0.04942071966927938 * f64::abs(self.b_r[49]));
                input_sample_r -= self.b_r[50]
                    * (0.09185015882996231 - 0.10420810015956679 * f64::abs(self.b_r[50]));
                input_sample_r -= self.b_r[51]
                    * (0.04011592913036545 - 0.10234174227772008 * f64::abs(self.b_r[51]));
                input_sample_r += self.b_r[52]
                    * (0.00992597785057113 + 0.05674042373836896 * f64::abs(self.b_r[52]));
                input_sample_r += self.b_r[53]
                    * (0.04921452178306781 - 0.0022269886711108 * f64::abs(self.b_r[53]));
                input_sample_r += self.b_r[54]
                    * (0.06096504883783566 - 0.04040426549982253 * f64::abs(self.b_r[54]));
                input_sample_r += self.b_r[55]
                    * (0.041135307187242 - 0.0419014359304996 * f64::abs(self.b_r[55]));
                input_sample_r += self.b_r[56]
                    * (0.0129269901765465 - 0.01121994018532499 * f64::abs(self.b_r[56]));
                input_sample_r -= self.b_r[57]
                    * (0.0043712313243187 - 0.02482497612289103 * f64::abs(self.b_r[57]));
                input_sample_r -= self.b_r[58]
                    * (0.02090571264211918 - 0.03732746039260295 * f64::abs(self.b_r[58]));
                input_sample_r -= self.b_r[59]
                    * (0.04749751678612051 - 0.02960060937328099 * f64::abs(self.b_r[59]));
                input_sample_r -= self.b_r[60]
                    * (0.07675095194206227 - 0.02241927084099648 * f64::abs(self.b_r[60]));
                input_sample_r -= self.b_r[61]
                    * (0.08879414028581609 - 0.01144281133042115 * f64::abs(self.b_r[61]));
                input_sample_r -= self.b_r[62]
                    * (0.0737885497499953 + 0.02518742701599147 * f64::abs(self.b_r[62]));
                input_sample_r -= self.b_r[63]
                    * (0.04677309194488959 + 0.08984657372223502 * f64::abs(self.b_r[63]));
                input_sample_r -= self.b_r[64]
                    * (0.02911874044176449 + 0.14202665940555093 * f64::abs(self.b_r[64]));
                input_sample_r -= self.b_r[65]
                    * (0.02103564720234969 + 0.14640411976171003 * f64::abs(self.b_r[65]));
                input_sample_r -= self.b_r[66]
                    * (0.0194062642910194 + 0.10867274382865903 * f64::abs(self.b_r[66]));
                input_sample_r -= self.b_r[67]
                    * (0.03965401793931531 + 0.04775225375522835 * f64::abs(self.b_r[67]));
                input_sample_r -= self.b_r[68]
                    * (0.08102486457314527 - 0.03204447425666343 * f64::abs(self.b_r[68]));
                input_sample_r -= self.b_r[69]
                    * (0.11794849372825778 - 0.1275566738269679 * f64::abs(self.b_r[69]));
                input_sample_r -= self.b_r[70]
                    * (0.11946469076758266 - 0.20151394599125422 * f64::abs(self.b_r[70]));
                input_sample_r -= self.b_r[71]
                    * (0.07404630324668053 - 0.21300634351769704 * f64::abs(self.b_r[71]));
                input_sample_r -= self.b_r[72]
                    * (0.00477584437144086 - 0.16864707684978708 * f64::abs(self.b_r[72]));
                input_sample_r += self.b_r[73]
                    * (0.0592482201437722 + 0.0939465144510945 * f64::abs(self.b_r[73]));
                input_sample_r += self.b_r[74]
                    * (0.1006098990745737 + 0.00419196431884887 * f64::abs(self.b_r[74]));
                input_sample_r += self.b_r[75]
                    * (0.10817907203844988 - 0.07459664480796091 * f64::abs(self.b_r[75]));
                input_sample_r += self.b_r[76]
                    * (0.08701102204768002 - 0.1112947743763056 * f64::abs(self.b_r[76]));
                input_sample_r += self.b_r[77]
                    * (0.05673785623180162 - 0.10638640242375266 * f64::abs(self.b_r[77]));
                input_sample_r += self.b_r[78]
                    * (0.02944190197442081 - 0.08499792583420167 * f64::abs(self.b_r[78]));
                input_sample_r += self.b_r[79]
                    * (0.01570145445652971 - 0.0619045684346532 * f64::abs(self.b_r[79]));
                input_sample_r += self.b_r[80]
                    * (0.02770233032476748 - 0.0457371313686548 * f64::abs(self.b_r[80]));
                input_sample_r += self.b_r[81]
                    * (0.0541716045917536 - 0.03965651064634598 * f64::abs(self.b_r[81]));
                input_sample_r += self.b_r[82]
                    * (0.06080831637644498 - 0.02909500789113911 * f64::abs(self.b_r[82]));
                temp = (input_sample_r + self.smooth_cab_br) / 3.0;
                self.smooth_cab_br = input_sample_r;
                input_sample_r = temp / 4.0;
                randy = f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.085;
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
