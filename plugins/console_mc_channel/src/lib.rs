//! ConsoleMCChannel · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, bit_shift, buffer, math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleMCChannel",
    "rscmcc",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("MidFreq", 0.25),
        Parameter::new("MidPeak", 0.0),
        Parameter::new("Bass", 0.5),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    avg_al: f64,
    avg_ar: f64,
    avg_bl: f64,
    avg_br: f64,
    avg_cl: f64,
    avg_cr: f64,
    sub_al: f64,
    sub_bl: f64,
    sub_ar: f64,
    sub_br: f64,
    pear_a: [f64; 18],
    pear_b: [f64; 22],
    mpk_l: Box<[f64]>,
    mpk_r: Box<[f64]>,
    f: [f64; 66],
    prevfreq_m_peak: f64,
    prevamount_m_peak: f64,
    mpc: i32,
    bass_a: f64,
    bass_b: f64,
    gain_a: f64,
    gain_b: f64,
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
            avg_al: 0.0,
            avg_ar: 0.0,
            avg_bl: 0.0,
            avg_br: 0.0,
            avg_cl: 0.0,
            avg_cr: 0.0,
            sub_al: 0.0,
            sub_bl: 0.0,
            sub_ar: 0.0,
            sub_br: 0.0,
            pear_a: [0.0; 18],
            pear_b: [0.0; 22],
            mpk_l: buffer(old.as_deref_mut().map(|s| &mut s.mpk_l), 0.0, 2005),
            mpk_r: buffer(old.map(|s| &mut s.mpk_r), 0.0, 2005),
            f: [0.0; 66],
            prevfreq_m_peak: -1.0,
            prevamount_m_peak: -1.0,
            mpc: 1,
            bass_a: 0.0,
            bass_b: 0.0,
            gain_a: 1.0,
            gain_b: 1.0,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_treble,
            control_mid_freq,
            control_mid_peak,
            control_bass,
            control_pan,
            control_fader,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 3);
        let mut fat_treble = f64::from(control_treble) * 6.0 - 3.0;
        self.bass_a = self.bass_b;
        self.bass_b = f64::from(control_bass) * 6.0 - 3.0;
        if fat_treble < 0.0 {
            fat_treble /= 3.0;
        }
        if self.bass_b < 0.0 {
            self.bass_b /= 3.0;
        }
        let mut freq_treble: f64 = 0.853;
        let mut freq_mid: f64 = 0.026912;
        match cycle_end {
            1 => {}
            2 => {
                freq_treble = 0.4265;
                freq_mid = 0.013456;
            }
            3 => {
                freq_treble = 0.21325;
                freq_mid = 0.006728;
            }
            _ => {}
        }
        let freq_m_peak = f64::powf(f64::from(control_mid_freq) + 0.16, 3.0);
        let amount_m_peak = f64::powf(f64::from(control_mid_peak), 2.0);
        let max_m_peak: i32 = (amount_m_peak * 63.0 + 1.0) as i32;
        if freq_m_peak != self.prevfreq_m_peak || amount_m_peak != self.prevamount_m_peak {
            {
                let mut x: i32 = 0;
                while x < max_m_peak {
                    if f64::from(x) * freq_m_peak < 0.7853981633974483 {
                        self.f[x as usize] = f64::sin(f64::from(x) * freq_m_peak * 4.0)
                            * freq_m_peak
                            * f64::sin(
                                f64::from(max_m_peak - x) / f64::from(max_m_peak)
                                    * std::f64::consts::FRAC_PI_2,
                            );
                    } else {
                        self.f[x as usize] = f64::cos(f64::from(x) * freq_m_peak)
                            * freq_m_peak
                            * f64::sin(
                                f64::from(max_m_peak - x) / f64::from(max_m_peak)
                                    * std::f64::consts::FRAC_PI_2,
                            );
                    }
                    x += 1;
                }
            }
            self.prevfreq_m_peak = freq_m_peak;
            self.prevamount_m_peak = amount_m_peak;
        }
        let [gain_l, gain_r] = bit_shift::pan(0, control_pan);
        self.gain_a = self.gain_b;
        self.gain_b = f64::from(control_fader) * 2.0;
        let sub_trim: f64 = 0.0046999 / overallscale;
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let gain: f64 = ramp.between(self.gain_a, self.gain_b);
            let bass: f64 = ramp.between(self.bass_a, self.bass_b);
            input_sample_l *= gain;
            input_sample_r *= gain;
            let mut bass_l: f64 = input_sample_l;
            let mut bass_r: f64 = input_sample_r;
            let mut slew: f64 = (bass_l - self.pear_a[0] + self.pear_a[1]) * freq_treble * 0.5;
            self.pear_a[0] = {
                bass_l =
                    freq_treble * bass_l + (1.0 - freq_treble) * (self.pear_a[0] + self.pear_a[1]);
                bass_l
            };
            self.pear_a[1] = slew;
            slew = (bass_r - self.pear_a[2] + self.pear_a[3]) * freq_treble * 0.5;
            self.pear_a[2] = {
                bass_r =
                    freq_treble * bass_r + (1.0 - freq_treble) * (self.pear_a[2] + self.pear_a[3]);
                bass_r
            };
            self.pear_a[3] = slew;
            slew = (bass_l - self.pear_a[4] + self.pear_a[5]) * freq_treble * 0.5;
            self.pear_a[4] = {
                bass_l =
                    freq_treble * bass_l + (1.0 - freq_treble) * (self.pear_a[4] + self.pear_a[5]);
                bass_l
            };
            self.pear_a[5] = slew;
            slew = (bass_r - self.pear_a[6] + self.pear_a[7]) * freq_treble * 0.5;
            self.pear_a[6] = {
                bass_r =
                    freq_treble * bass_r + (1.0 - freq_treble) * (self.pear_a[6] + self.pear_a[7]);
                bass_r
            };
            self.pear_a[7] = slew;
            slew = (bass_l - self.pear_a[8] + self.pear_a[9]) * freq_treble * 0.5;
            self.pear_a[8] = {
                bass_l =
                    freq_treble * bass_l + (1.0 - freq_treble) * (self.pear_a[8] + self.pear_a[9]);
                bass_l
            };
            self.pear_a[9] = slew;
            slew = (bass_r - self.pear_a[10] + self.pear_a[11]) * freq_treble * 0.5;
            self.pear_a[10] = {
                bass_r = freq_treble * bass_r
                    + (1.0 - freq_treble) * (self.pear_a[10] + self.pear_a[11]);
                bass_r
            };
            self.pear_a[11] = slew;
            slew = (bass_l - self.pear_a[12] + self.pear_a[13]) * freq_treble * 0.5;
            self.pear_a[12] = {
                bass_l = freq_treble * bass_l
                    + (1.0 - freq_treble) * (self.pear_a[12] + self.pear_a[13]);
                bass_l
            };
            self.pear_a[13] = slew;
            slew = (bass_r - self.pear_a[14] + self.pear_a[15]) * freq_treble * 0.5;
            self.pear_a[14] = {
                bass_r = freq_treble * bass_r
                    + (1.0 - freq_treble) * (self.pear_a[14] + self.pear_a[15]);
                bass_r
            };
            self.pear_a[15] = slew;
            let mut treble_l: f64 = input_sample_l - bass_l;
            input_sample_l = bass_l;
            let mut treble_r: f64 = input_sample_r - bass_r;
            input_sample_r = bass_r;
            slew = (bass_l - self.pear_b[0] + self.pear_b[1]) * freq_mid * 0.5;
            self.pear_b[0] = {
                bass_l = freq_mid * bass_l + (1.0 - freq_mid) * (self.pear_b[0] + self.pear_b[1]);
                bass_l
            };
            self.pear_b[1] = slew;
            slew = (bass_r - self.pear_b[2] + self.pear_b[3]) * freq_mid * 0.5;
            self.pear_b[2] = {
                bass_r = freq_mid * bass_r + (1.0 - freq_mid) * (self.pear_b[2] + self.pear_b[3]);
                bass_r
            };
            self.pear_b[3] = slew;
            slew = (bass_l - self.pear_b[4] + self.pear_b[5]) * freq_mid * 0.5;
            self.pear_b[4] = {
                bass_l = freq_mid * bass_l + (1.0 - freq_mid) * (self.pear_b[4] + self.pear_b[5]);
                bass_l
            };
            self.pear_b[5] = slew;
            slew = (bass_r - self.pear_b[6] + self.pear_b[7]) * freq_mid * 0.5;
            self.pear_b[6] = {
                bass_r = freq_mid * bass_r + (1.0 - freq_mid) * (self.pear_b[6] + self.pear_b[7]);
                bass_r
            };
            self.pear_b[7] = slew;
            slew = (bass_l - self.pear_b[8] + self.pear_b[9]) * freq_mid * 0.5;
            self.pear_b[8] = {
                bass_l = freq_mid * bass_l + (1.0 - freq_mid) * (self.pear_b[8] + self.pear_b[9]);
                bass_l
            };
            self.pear_b[9] = slew;
            slew = (bass_r - self.pear_b[10] + self.pear_b[11]) * freq_mid * 0.5;
            self.pear_b[10] = {
                bass_r = freq_mid * bass_r + (1.0 - freq_mid) * (self.pear_b[10] + self.pear_b[11]);
                bass_r
            };
            self.pear_b[11] = slew;
            slew = (bass_l - self.pear_b[12] + self.pear_b[13]) * freq_mid * 0.5;
            self.pear_b[12] = {
                bass_l = freq_mid * bass_l + (1.0 - freq_mid) * (self.pear_b[12] + self.pear_b[13]);
                bass_l
            };
            self.pear_b[13] = slew;
            slew = (bass_r - self.pear_b[14] + self.pear_b[15]) * freq_mid * 0.5;
            self.pear_b[14] = {
                bass_r = freq_mid * bass_r + (1.0 - freq_mid) * (self.pear_b[14] + self.pear_b[15]);
                bass_r
            };
            self.pear_b[15] = slew;
            slew = (bass_l - self.pear_b[16] + self.pear_b[17]) * freq_mid * 0.5;
            self.pear_b[16] = {
                bass_l = freq_mid * bass_l + (1.0 - freq_mid) * (self.pear_b[16] + self.pear_b[17]);
                bass_l
            };
            self.pear_b[17] = slew;
            slew = (bass_r - self.pear_b[18] + self.pear_b[19]) * freq_mid * 0.5;
            self.pear_b[18] = {
                bass_r = freq_mid * bass_r + (1.0 - freq_mid) * (self.pear_b[18] + self.pear_b[19]);
                bass_r
            };
            self.pear_b[19] = slew;
            let mut mid_l: f64 = input_sample_l - bass_l;
            let mut mid_r: f64 = input_sample_r - bass_r;
            let mut w: f64;
            let mut avg: f64;
            if overallscale > 1.1 {
                avg = (treble_l + self.avg_al) * 0.5;
                self.avg_al = treble_l;
                treble_l = avg;
                avg = (treble_r + self.avg_ar) * 0.5;
                self.avg_ar = treble_r;
                treble_r = avg;
                if overallscale > 2.1 {
                    avg = (treble_l + self.avg_bl) * 0.5;
                    self.avg_bl = treble_l;
                    treble_l = avg;
                    avg = (treble_r + self.avg_br) * 0.5;
                    self.avg_br = treble_r;
                    treble_r = avg;
                }
            }
            if fat_treble > 0.0 {
                w = fat_treble;
                if w > 1.0 {
                    w = 1.0;
                }
                treble_l =
                    treble_l * (1.0 - w) + f64::sin(treble_l * std::f64::consts::FRAC_PI_2) * w;
                treble_r =
                    treble_r * (1.0 - w) + f64::sin(treble_r * std::f64::consts::FRAC_PI_2) * w;
                if fat_treble > 1.0 {
                    w = fat_treble - 1.0;
                    if w > 1.0 {
                        w = 1.0;
                    }
                    treble_l =
                        treble_l * (1.0 - w) + f64::sin(treble_l * std::f64::consts::FRAC_PI_2) * w;
                    treble_r =
                        treble_r * (1.0 - w) + f64::sin(treble_r * std::f64::consts::FRAC_PI_2) * w;
                    if fat_treble > 2.0 {
                        w = fat_treble - 2.0;
                        treble_l = treble_l * (1.0 - w)
                            + f64::sin(treble_l * std::f64::consts::FRAC_PI_2) * w;
                        treble_r = treble_r * (1.0 - w)
                            + f64::sin(treble_r * std::f64::consts::FRAC_PI_2) * w;
                    }
                }
            }
            if fat_treble < 0.0 {
                treble_l = treble_l.clamp(-1.0, 1.0);
                treble_r = treble_r.clamp(-1.0, 1.0);
                w = -fat_treble;
                if w > 1.0 {
                    w = 1.0;
                }
                if treble_l > 0.0 {
                    treble_l = treble_l * (1.0 - w) + (1.0 - f64::cos(treble_l)) * f64::sin(w);
                } else {
                    treble_l = treble_l * (1.0 - w) + (-1.0 + f64::cos(-treble_l)) * f64::sin(w);
                }
                if treble_r > 0.0 {
                    treble_r = treble_r * (1.0 - w) + (1.0 - f64::cos(treble_r)) * f64::sin(w);
                } else {
                    treble_r = treble_r * (1.0 - w) + (-1.0 + f64::cos(-treble_r)) * f64::sin(w);
                }
            }
            if overallscale > 1.1 {
                avg = (treble_l + self.avg_cl) * 0.5;
                self.avg_cl = treble_l;
                treble_l = avg;
                avg = (treble_r + self.avg_cr) * 0.5;
                self.avg_cr = treble_r;
                treble_r = avg;
            }
            self.mpc += 1;
            if self.mpc < 1 || self.mpc > 2001 {
                self.mpc = 1;
            }
            self.mpk_l[self.mpc as usize] = mid_l;
            self.mpk_r[self.mpc as usize] = mid_r;
            let mut mid_m_peak_l: f64 = 0.0;
            let mut mid_m_peak_r: f64 = 0.0;
            {
                let mut x: i32 = 0;
                while x < max_m_peak {
                    let mut y: i32 = i32::wrapping_mul(x, cycle_end);
                    match cycle_end {
                        1 => {
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize];
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize];
                        }
                        2 => {
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.5;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.5;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.5;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.5;
                        }
                        3 => {
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                        }
                        4 => {
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                        }
                        _ => {}
                    }
                    x += 1;
                }
            }
            mid_l = mid_m_peak_l * amount_m_peak
                + (if 1.5 - amount_m_peak > 1.0 {
                    mid_l
                } else {
                    mid_l * (1.5 - amount_m_peak)
                });
            mid_r = mid_m_peak_r * amount_m_peak
                + (if 1.5 - amount_m_peak > 1.0 {
                    mid_r
                } else {
                    mid_r * (1.5 - amount_m_peak)
                });
            bass_l = bass_l.clamp(-1.0, 1.0);
            bass_r = bass_r.clamp(-1.0, 1.0);
            if bass > 0.0 {
                w = bass;
                if w > 1.0 {
                    w = 1.0;
                }
                bass_l =
                    bass_l * (1.0 - w) + f64::sin(bass_l * std::f64::consts::FRAC_PI_2) * w * 1.6;
                bass_r =
                    bass_r * (1.0 - w) + f64::sin(bass_r * std::f64::consts::FRAC_PI_2) * w * 1.6;
                if bass > 1.0 {
                    w = bass - 1.0;
                    if w > 1.0 {
                        w = 1.0;
                    }
                    bass_l = bass_l * (1.0 - w)
                        + f64::sin(bass_l * std::f64::consts::FRAC_PI_2) * w * 1.4;
                    bass_r = bass_r * (1.0 - w)
                        + f64::sin(bass_r * std::f64::consts::FRAC_PI_2) * w * 1.4;
                    if bass > 2.0 {
                        w = bass - 2.0;
                        bass_l = bass_l * (1.0 - w)
                            + f64::sin(bass_l * std::f64::consts::FRAC_PI_2) * w * 1.2;
                        bass_r = bass_r * (1.0 - w)
                            + f64::sin(bass_r * std::f64::consts::FRAC_PI_2) * w * 1.2;
                    }
                }
            }
            if bass < 0.0 {
                w = -bass;
                if w > 1.0 {
                    w = 1.0;
                }
                if bass_l > 0.0 {
                    bass_l = bass_l * (1.0 - w) + (1.0 - f64::cos(bass_l)) * f64::sin(w);
                } else {
                    bass_l = bass_l * (1.0 - w) + (-1.0 + f64::cos(-bass_l)) * f64::sin(w);
                }
                if bass_r > 0.0 {
                    bass_r = bass_r * (1.0 - w) + (1.0 - f64::cos(bass_r)) * f64::sin(w);
                } else {
                    bass_r = bass_r * (1.0 - w) + (-1.0 + f64::cos(-bass_r)) * f64::sin(w);
                }
            }
            let mut sub_sample_l: f64 = bass_l * sub_trim;
            let mut sub_sample_r: f64 = bass_r * sub_trim;
            sub_sample_l = math::bass_stage(&mut self.sub_al, sub_sample_l);
            sub_sample_r = math::bass_stage(&mut self.sub_ar, sub_sample_r);
            sub_sample_l = math::bass_stage(&mut self.sub_bl, sub_sample_l);
            sub_sample_r = math::bass_stage(&mut self.sub_br, sub_sample_r);
            sub_sample_l = sub_sample_l.clamp(-0.25, 0.25);
            sub_sample_r = sub_sample_r.clamp(-0.25, 0.25);
            bass_l -= sub_sample_l * 16.0;
            bass_r -= sub_sample_r * 16.0;
            input_sample_l = (bass_l + mid_l + treble_l) * gain_l;
            input_sample_r = (bass_r + mid_r + treble_r) * gain_r;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
