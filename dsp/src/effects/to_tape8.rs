//! ToTape8 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToTape8",
    "rstotw",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Tilt", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Flutter", 0.5),
        Parameter::new("FlutSpd", 0.5),
        Parameter::new("Bias", 0.5),
        Parameter::new("HeadBmp", 0.5),
        Parameter::new("HeadFrq", 0.5)
            .curve(|x| x * x * 175.0 + 25.0)
            .unit("Hz"),
        Parameter::new("Output", 0.5),
    ],
)
.with_latency(1);

const THRESHOLD1: usize = 2;
const THRESHOLD2: usize = 5;
const THRESHOLD3: usize = 8;
const THRESHOLD4: usize = 11;
const THRESHOLD5: usize = 14;
const THRESHOLD6: usize = 17;
const THRESHOLD7: usize = 20;
const THRESHOLD8: usize = 23;
const THRESHOLD9: usize = 26;
const GSLEW_TOTAL: i32 = 27;
const HDB_FREQ: usize = 0;
const HDB_RESO: usize = 1;
const HDB_A0: usize = 2;
const HDB_A1: usize = 3;
const HDB_A2: usize = 4;
const HDB_B1: usize = 5;
const HDB_B2: usize = 6;
const HDB_S_L1: usize = 7;
const HDB_S_L2: usize = 8;
const HDB_S_R1: usize = 9;
const HDB_S_R2: usize = 10;
#[derive(Debug)]
struct State {
    iir_enc_l: f64,
    iir_dec_l: f64,
    comp_enc_l: f64,
    comp_dec_l: f64,
    avg_enc_l: f64,
    avg_dec_l: f64,
    iir_enc_r: f64,
    iir_dec_r: f64,
    comp_enc_r: f64,
    comp_dec_r: f64,
    avg_enc_r: f64,
    avg_dec_r: f64,
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    sweep_l: f64,
    sweep_r: f64,
    nextmax_l: f64,
    nextmax_r: f64,
    gcount: i32,
    gslew: [f64; 27],
    iir_mid_roller_l: f64,
    iir_low_cutoff_l: f64,
    iir_mid_roller_r: f64,
    iir_low_cutoff_r: f64,
    head_bump_l: f64,
    head_bump_r: f64,
    hdb_a: [f64; 11],
    hdb_b: [f64; 11],
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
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
            iir_enc_l: 0.0,
            iir_dec_l: 0.0,
            comp_enc_l: 1.0,
            comp_dec_l: 1.0,
            avg_enc_l: 0.0,
            avg_dec_l: 0.0,
            iir_enc_r: 0.0,
            iir_dec_r: 0.0,
            comp_enc_r: 1.0,
            comp_dec_r: 1.0,
            avg_enc_r: 0.0,
            avg_dec_r: 0.0,
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 1002),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 1002),
            sweep_l: std::f64::consts::PI,
            sweep_r: std::f64::consts::PI,
            nextmax_l: 0.5,
            nextmax_r: 0.5,
            gcount: 0,
            gslew: [0.0; 27],
            iir_mid_roller_l: 0.0,
            iir_low_cutoff_l: 0.0,
            iir_mid_roller_r: 0.0,
            iir_low_cutoff_r: 0.0,
            head_bump_l: 0.0,
            head_bump_r: 0.0,
            hdb_a: [0.0; 11],
            hdb_b: [0.0; 11],
            last_sample_l: 0.0,
            intermediate_l: [0.0; 16],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 16],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<9> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_tilt, control_shape, control_flutter, control_flut_spd, control_bias, control_head_bmp, control_head_frq, control_output] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let input_gain = f64::powf(f64::from(control_input) * 2.0, 2.0);
        let dubly_amount = f64::from(control_tilt) * 2.0;
        let mut outly_amount: f64 = (1.0 - f64::from(control_tilt)) * -2.0;
        if outly_amount < -1.0 {
            outly_amount = -1.0;
        }
        let iir_enc_freq: f64 = (1.0 - f64::from(control_shape)) / overallscale;
        let iir_dec_freq = f64::from(control_shape) / overallscale;
        let iir_mid_freq = (f64::from(control_shape) * 0.618 + 0.382) / overallscale;
        let mut flut_depth = f64::powf(f64::from(control_flutter), 6.0) * overallscale * 50.0;
        if flut_depth > 498.0 {
            flut_depth = 498.0;
        }
        let flut_frequency: f64 = 0.02 * f64::powf(f64::from(control_flut_spd), 3.0) / overallscale;
        let bias = f64::from(control_bias) * 2.0 - 1.0;
        let mut under_bias = f64::powf(bias, 4.0) * 0.25 / overallscale;
        let mut over_bias = f64::powf(1.0 - bias, 3.0) / overallscale;
        if bias > 0.0 {
            under_bias = 0.0;
        }
        if bias < 0.0 {
            over_bias = 1.0 / overallscale;
        }
        self.gslew[THRESHOLD9] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD8] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD7] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD6] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD5] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD4] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD3] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD2] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD1] = over_bias;

        let head_bump_drive = f64::from(control_head_bmp) * 0.1 / overallscale;
        let head_bump_mix = f64::from(control_head_bmp) * 0.5;
        let sub_curve = f64::sin(f64::from(control_head_bmp) * std::f64::consts::PI);
        let iir_sub_freq: f64 = sub_curve * 0.008 / overallscale;
        self.hdb_a[HDB_FREQ] =
            (f64::from(control_head_frq * control_head_frq) * 175.0 + 25.0) / sample_rate;
        self.hdb_b[HDB_FREQ] = self.hdb_a[HDB_FREQ] * 0.9375;
        self.hdb_b[HDB_RESO] = {
            self.hdb_a[HDB_RESO] = 0.6180339887498949;
            self.hdb_a[HDB_RESO]
        };
        self.hdb_b[HDB_A1] = {
            self.hdb_a[HDB_A1] = 0.0;
            self.hdb_a[HDB_A1]
        };
        let mut k = f64::tan(std::f64::consts::PI * self.hdb_a[HDB_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.hdb_a[HDB_RESO] + k * k);
        self.hdb_a[HDB_A0] = k / self.hdb_a[HDB_RESO] * norm;
        self.hdb_a[HDB_A2] = -self.hdb_a[HDB_A0];
        self.hdb_a[HDB_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hdb_a[HDB_B2] = (1.0 - k / self.hdb_a[HDB_RESO] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.hdb_b[HDB_FREQ]);
        norm = 1.0 / (1.0 + k / self.hdb_b[HDB_RESO] + k * k);
        self.hdb_b[HDB_A0] = k / self.hdb_b[HDB_RESO] * norm;
        self.hdb_b[HDB_A2] = -self.hdb_b[HDB_A0];
        self.hdb_b[HDB_B1] = 2.0 * (k * k - 1.0) * norm;
        self.hdb_b[HDB_B2] = (1.0 - k / self.hdb_b[HDB_RESO] + k * k) * norm;
        let output_gain = f64::from(control_output) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if input_gain != 1.0 {
                input_sample_l *= input_gain;
                input_sample_r *= input_gain;
            }
            self.iir_enc_l = self.iir_enc_l * (1.0 - iir_enc_freq) + input_sample_l * iir_enc_freq;
            let mut high_part: f64 = (input_sample_l - self.iir_enc_l) * 2.848;
            high_part += self.avg_enc_l;
            self.avg_enc_l = (input_sample_l - self.iir_enc_l) * 1.152;
            high_part = high_part.clamp(-1.0, 1.0);
            let mut dubly = f64::abs(high_part);
            if dubly > 0.0 {
                let adjust: f64 = f64::ln(1.0 + 255.0 * dubly) / 2.40823996531;
                if adjust > 0.0 {
                    dubly /= adjust;
                }
                self.comp_enc_l = self.comp_enc_l * (1.0 - iir_enc_freq) + dubly * iir_enc_freq;
                input_sample_l += high_part * self.comp_enc_l * dubly_amount;
            }
            self.iir_enc_r = self.iir_enc_r * (1.0 - iir_enc_freq) + input_sample_r * iir_enc_freq;
            high_part = (input_sample_r - self.iir_enc_r) * 2.848;
            high_part += self.avg_enc_r;
            self.avg_enc_r = (input_sample_r - self.iir_enc_r) * 1.152;
            high_part = high_part.clamp(-1.0, 1.0);
            dubly = f64::abs(high_part);
            if dubly > 0.0 {
                let adjust: f64 = f64::ln(1.0 + 255.0 * dubly) / 2.40823996531;
                if adjust > 0.0 {
                    dubly /= adjust;
                }
                self.comp_enc_r = self.comp_enc_r * (1.0 - iir_enc_freq) + dubly * iir_enc_freq;
                input_sample_r += high_part * self.comp_enc_r * dubly_amount;
            }
            if flut_depth > 0.0 {
                if self.gcount < 0 || self.gcount > 999 {
                    self.gcount = 999;
                }
                self.d_l[self.gcount as usize] = input_sample_l;
                let mut count: i32 = self.gcount;
                let mut offset: f64 = flut_depth + flut_depth * f64::sin(self.sweep_l);
                self.sweep_l += self.nextmax_l * flut_frequency;
                if self.sweep_l > std::f64::consts::PI * 2.0 {
                    self.sweep_l -= std::f64::consts::PI * 2.0;
                    let flut_a: f64 =
                        0.24 + f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.74;
                    crate::noise::xorshift(&mut self.noise.left);
                    let flut_b: f64 =
                        0.24 + f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.74;
                    if f64::abs(flut_a - f64::sin(self.sweep_r + self.nextmax_r))
                        < f64::abs(flut_b - f64::sin(self.sweep_r + self.nextmax_r))
                    {
                        self.nextmax_l = flut_a;
                    } else {
                        self.nextmax_l = flut_b;
                    }
                }
                count = i32::wrapping_add(count, f64::floor(offset) as i32);
                input_sample_l = self.d_l[(count - (if count > 999 { 1000 } else { 0 })) as usize]
                    * (1.0 - (offset - f64::floor(offset)));
                input_sample_l += self.d_l
                    [(count + 1 - (if count + 1 > 999 { 1000 } else { 0 })) as usize]
                    * (offset - f64::floor(offset));
                self.d_r[self.gcount as usize] = input_sample_r;
                count = self.gcount;
                offset = flut_depth + flut_depth * f64::sin(self.sweep_r);
                self.sweep_r += self.nextmax_r * flut_frequency;
                if self.sweep_r > std::f64::consts::PI * 2.0 {
                    self.sweep_r -= std::f64::consts::PI * 2.0;
                    let flut_a: f64 =
                        0.24 + f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.74;
                    crate::noise::xorshift(&mut self.noise.right);
                    let flut_b: f64 =
                        0.24 + f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.74;
                    if f64::abs(flut_a - f64::sin(self.sweep_l + self.nextmax_l))
                        < f64::abs(flut_b - f64::sin(self.sweep_l + self.nextmax_l))
                    {
                        self.nextmax_r = flut_a;
                    } else {
                        self.nextmax_r = flut_b;
                    }
                }
                count = i32::wrapping_add(count, f64::floor(offset) as i32);
                input_sample_r = self.d_r[(count - (if count > 999 { 1000 } else { 0 })) as usize]
                    * (1.0 - (offset - f64::floor(offset)));
                input_sample_r += self.d_r
                    [(count + 1 - (if count + 1 > 999 { 1000 } else { 0 })) as usize]
                    * (offset - f64::floor(offset));
                self.gcount -= 1;
            }
            if f64::abs(bias) > 0.001 {
                {
                    let mut x: i32 = 0;
                    while x < GSLEW_TOTAL {
                        if under_bias > 0.0 {
                            let mut stuck: f64 =
                                f64::abs(input_sample_l - self.gslew[x as usize] / 0.975)
                                    / under_bias;
                            if stuck < 1.0 {
                                input_sample_l = input_sample_l * stuck
                                    + self.gslew[x as usize] / 0.975 * (1.0 - stuck);
                            }
                            stuck = f64::abs(input_sample_r - self.gslew[(x + 1) as usize] / 0.975)
                                / under_bias;
                            if stuck < 1.0 {
                                input_sample_r = input_sample_r * stuck
                                    + self.gslew[(x + 1) as usize] / 0.975 * (1.0 - stuck);
                            }
                        }
                        if input_sample_l - self.gslew[x as usize] > self.gslew[(x + 2) as usize] {
                            input_sample_l = self.gslew[x as usize] + self.gslew[(x + 2) as usize];
                        }
                        if -(input_sample_l - self.gslew[x as usize]) > self.gslew[(x + 2) as usize]
                        {
                            input_sample_l = self.gslew[x as usize] - self.gslew[(x + 2) as usize];
                        }
                        self.gslew[x as usize] = input_sample_l * 0.975;
                        if input_sample_r - self.gslew[(x + 1) as usize]
                            > self.gslew[(x + 2) as usize]
                        {
                            input_sample_r =
                                self.gslew[(x + 1) as usize] + self.gslew[(x + 2) as usize];
                        }
                        if -(input_sample_r - self.gslew[(x + 1) as usize])
                            > self.gslew[(x + 2) as usize]
                        {
                            input_sample_r =
                                self.gslew[(x + 1) as usize] - self.gslew[(x + 2) as usize];
                        }
                        self.gslew[(x + 1) as usize] = input_sample_r * 0.975;
                        x = i32::wrapping_add(x, 3);
                    }
                }
            }
            self.iir_mid_roller_l =
                self.iir_mid_roller_l * (1.0 - iir_mid_freq) + input_sample_l * iir_mid_freq;
            let mut highs_sample_l: f64 = input_sample_l - self.iir_mid_roller_l;
            let mut lows_sample_l: f64 = self.iir_mid_roller_l;
            if iir_sub_freq > 0.0 {
                self.iir_low_cutoff_l =
                    self.iir_low_cutoff_l * (1.0 - iir_sub_freq) + lows_sample_l * iir_sub_freq;
                lows_sample_l -= self.iir_low_cutoff_l;
            }
            lows_sample_l = lows_sample_l.clamp(-1.57079633, 1.57079633);
            lows_sample_l = f64::sin(lows_sample_l);
            let mut thinned_high_sample = f64::abs(highs_sample_l) * 1.57079633;
            if thinned_high_sample > 1.57079633 {
                thinned_high_sample = 1.57079633;
            }
            thinned_high_sample = 1.0 - f64::cos(thinned_high_sample);
            if highs_sample_l < 0.0 {
                thinned_high_sample = -thinned_high_sample;
            }
            highs_sample_l -= thinned_high_sample;
            self.iir_mid_roller_r =
                self.iir_mid_roller_r * (1.0 - iir_mid_freq) + input_sample_r * iir_mid_freq;
            let mut highs_sample_r: f64 = input_sample_r - self.iir_mid_roller_r;
            let mut lows_sample_r: f64 = self.iir_mid_roller_r;
            if iir_sub_freq > 0.0 {
                self.iir_low_cutoff_r =
                    self.iir_low_cutoff_r * (1.0 - iir_sub_freq) + lows_sample_r * iir_sub_freq;
                lows_sample_r -= self.iir_low_cutoff_r;
            }
            lows_sample_r = lows_sample_r.clamp(-1.57079633, 1.57079633);
            lows_sample_r = f64::sin(lows_sample_r);
            thinned_high_sample = f64::abs(highs_sample_r) * 1.57079633;
            if thinned_high_sample > 1.57079633 {
                thinned_high_sample = 1.57079633;
            }
            thinned_high_sample = 1.0 - f64::cos(thinned_high_sample);
            if highs_sample_r < 0.0 {
                thinned_high_sample = -thinned_high_sample;
            }
            highs_sample_r -= thinned_high_sample;
            let mut head_bump_sample_l: f64 = 0.0;
            let mut head_bump_sample_r: f64 = 0.0;
            if head_bump_mix > 0.0 {
                self.head_bump_l += lows_sample_l * head_bump_drive;
                self.head_bump_l -= self.head_bump_l
                    * self.head_bump_l
                    * self.head_bump_l
                    * (0.0618 / f64::sqrt(overallscale));
                self.head_bump_r += lows_sample_r * head_bump_drive;
                self.head_bump_r -= self.head_bump_r
                    * self.head_bump_r
                    * self.head_bump_r
                    * (0.0618 / f64::sqrt(overallscale));
                let head_biq_sample_l: f64 =
                    self.head_bump_l * self.hdb_a[HDB_A0] + self.hdb_a[HDB_S_L1];
                self.hdb_a[HDB_S_L1] = self.head_bump_l * self.hdb_a[HDB_A1]
                    - head_biq_sample_l * self.hdb_a[HDB_B1]
                    + self.hdb_a[HDB_S_L2];
                self.hdb_a[HDB_S_L2] =
                    self.head_bump_l * self.hdb_a[HDB_A2] - head_biq_sample_l * self.hdb_a[HDB_B2];
                head_bump_sample_l = head_biq_sample_l * self.hdb_b[HDB_A0] + self.hdb_b[HDB_S_L1];
                self.hdb_b[HDB_S_L1] = head_biq_sample_l * self.hdb_b[HDB_A1]
                    - head_bump_sample_l * self.hdb_b[HDB_B1]
                    + self.hdb_b[HDB_S_L2];
                self.hdb_b[HDB_S_L2] = head_biq_sample_l * self.hdb_b[HDB_A2]
                    - head_bump_sample_l * self.hdb_b[HDB_B2];
                let head_biq_sample_r: f64 =
                    self.head_bump_r * self.hdb_a[HDB_A0] + self.hdb_a[HDB_S_R1];
                self.hdb_a[HDB_S_R1] = self.head_bump_r * self.hdb_a[HDB_A1]
                    - head_biq_sample_r * self.hdb_a[HDB_B1]
                    + self.hdb_a[HDB_S_R2];
                self.hdb_a[HDB_S_R2] =
                    self.head_bump_r * self.hdb_a[HDB_A2] - head_biq_sample_r * self.hdb_a[HDB_B2];
                head_bump_sample_r = head_biq_sample_r * self.hdb_b[HDB_A0] + self.hdb_b[HDB_S_R1];
                self.hdb_b[HDB_S_R1] = head_biq_sample_r * self.hdb_b[HDB_A1]
                    - head_bump_sample_r * self.hdb_b[HDB_B1]
                    + self.hdb_b[HDB_S_R2];
                self.hdb_b[HDB_S_R2] = head_biq_sample_r * self.hdb_b[HDB_A2]
                    - head_bump_sample_r * self.hdb_b[HDB_B2];
            }
            input_sample_l = lows_sample_l + highs_sample_l + head_bump_sample_l * head_bump_mix;
            input_sample_r = lows_sample_r + highs_sample_r + head_bump_sample_r * head_bump_mix;
            self.iir_dec_l = self.iir_dec_l * (1.0 - iir_dec_freq) + input_sample_l * iir_dec_freq;
            high_part = (input_sample_l - self.iir_dec_l) * 2.628;
            high_part += self.avg_dec_l;
            self.avg_dec_l = (input_sample_l - self.iir_dec_l) * 1.372;
            high_part = high_part.clamp(-1.0, 1.0);
            dubly = f64::abs(high_part);
            if dubly > 0.0 {
                let adjust: f64 = f64::ln(1.0 + 255.0 * dubly) / 2.40823996531;
                if adjust > 0.0 {
                    dubly /= adjust;
                }
                self.comp_dec_l = self.comp_dec_l * (1.0 - iir_dec_freq) + dubly * iir_dec_freq;
                input_sample_l += high_part * self.comp_dec_l * outly_amount;
            }
            self.iir_dec_r = self.iir_dec_r * (1.0 - iir_dec_freq) + input_sample_r * iir_dec_freq;
            high_part = (input_sample_r - self.iir_dec_r) * 2.628;
            high_part += self.avg_dec_r;
            self.avg_dec_r = (input_sample_r - self.iir_dec_r) * 1.372;
            high_part = high_part.clamp(-1.0, 1.0);
            dubly = f64::abs(high_part);
            if dubly > 0.0 {
                let adjust: f64 = f64::ln(1.0 + 255.0 * dubly) / 2.40823996531;
                if adjust > 0.0 {
                    dubly /= adjust;
                }
                self.comp_dec_r = self.comp_dec_r * (1.0 - iir_dec_freq) + dubly * iir_dec_freq;
                input_sample_r += high_part * self.comp_dec_r * outly_amount;
            }
            if output_gain != 1.0 {
                input_sample_l *= output_gain;
                input_sample_r *= output_gain;
            }
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = 0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9549925859 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.7058208 + self.last_sample_l * 0.2609148;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = -0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9549925859 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.7058208 + self.last_sample_l * 0.2609148;
            }
            self.intermediate_l[spacing as usize] = input_sample_l;
            input_sample_l = self.last_sample_l;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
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
            self.intermediate_r[spacing as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
