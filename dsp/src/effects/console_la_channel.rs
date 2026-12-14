//! ConsoleLAChannel · Airwindows (MIT)
use crate::{bit_shift, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleLAChannel",
    "rsclac",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    sub_al: f64,
    sub_ar: f64,
    sub_bl: f64,
    sub_br: f64,
    sub_cl: f64,
    sub_cr: f64,
    hull_l: Box<[f64]>,
    hull_r: Box<[f64]>,
    hullp: i32,
    pear_b: [f64; 22],
    mid_a: f64,
    mid_b: f64,
    bass_a: f64,
    bass_b: f64,
    gain_a: f64,
    gain_b: f64,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            sub_al: 0.0,
            sub_ar: 0.0,
            sub_bl: 0.0,
            sub_br: 0.0,
            sub_cl: 0.0,
            sub_cr: 0.0,
            hull_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.hull_l), 0.0, 225),
            hull_r: crate::buffer(old.map(|s| &mut s.hull_r), 0.0, 225),
            hullp: 1,
            pear_b: [0.0; 22],
            mid_a: 0.0,
            mid_b: 0.0,
            bass_a: 0.0,
            bass_b: 0.0,
            gain_a: 1.0,
            gain_b: 1.0,
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_treble, control_mid, control_bass, control_pan, control_fader] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        let limit: i32 = i32::wrapping_mul(4, cycle_end);
        let divisor: f64 = 2.0 / f64::from(limit);
        let mut treble = f64::from(control_treble) * 6.0 - 3.0;
        self.mid_a = self.mid_b;
        self.mid_b = f64::from(control_mid) * 6.0 - 3.0;
        self.bass_a = self.bass_b;
        self.bass_b = f64::from(control_bass) * 6.0 - 3.0;
        if treble < 0.0 {
            treble /= 3.0;
        }
        if self.mid_b < 0.0 {
            self.mid_b /= 3.0;
        }
        if self.bass_b < 0.0 {
            self.bass_b /= 3.0;
        }
        let mut freq_mid: f64 = 0.024;
        match cycle_end {
            1 => {}
            2 => {
                freq_mid = 0.012;
            }
            3 => {
                freq_mid = 0.006;
            }
            _ => {}
        }
        let [gain_l, gain_r] = bit_shift::pan(0, control_pan);
        self.gain_a = self.gain_b;
        self.gain_b = f64::from(control_fader) * 2.0;
        let sub_trim: f64 = 0.0011 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let gain: f64 = self.gain_a * temp + self.gain_b * (1.0 - temp);
            let mid: f64 = self.mid_a * temp + self.mid_b * (1.0 - temp);
            let bass: f64 = self.bass_a * temp + self.bass_b * (1.0 - temp);
            self.hullp -= 1;
            if self.hullp < 0 {
                self.hullp = i32::wrapping_add(self.hullp, 60);
            }
            self.hull_l[self.hullp as usize] = {
                self.hull_l[(self.hullp + 60) as usize] = input_sample_l;
                self.hull_l[(self.hullp + 60) as usize]
            };
            self.hull_r[self.hullp as usize] = {
                self.hull_r[(self.hullp + 60) as usize] = input_sample_r;
                self.hull_r[(self.hullp + 60) as usize]
            };
            let mut x: i32 = self.hullp;
            let mut bass_l: f64 = 0.0;
            let mut bass_r: f64 = 0.0;
            while x < self.hullp + limit / 2 {
                bass_l += self.hull_l[x as usize] * divisor;
                bass_r += self.hull_r[x as usize] * divisor;
                x += 1;
            }
            bass_l += bass_l * 0.125;
            bass_r += bass_r * 0.125;
            while x < self.hullp + limit {
                bass_l -= self.hull_l[x as usize] * 0.125 * divisor;
                bass_r -= self.hull_r[x as usize] * 0.125 * divisor;
                x += 1;
            }
            self.hull_l[(self.hullp + 20) as usize] = {
                self.hull_l[(self.hullp + 80) as usize] = bass_l;
                self.hull_l[(self.hullp + 80) as usize]
            };
            self.hull_r[(self.hullp + 20) as usize] = {
                self.hull_r[(self.hullp + 80) as usize] = bass_r;
                self.hull_r[(self.hullp + 80) as usize]
            };
            x = self.hullp + 20;
            bass_l = {
                bass_r = 0.0;
                bass_r
            };
            while x < self.hullp + 20 + limit / 2 {
                bass_l += self.hull_l[x as usize] * divisor;
                bass_r += self.hull_r[x as usize] * divisor;
                x += 1;
            }
            bass_l += bass_l * 0.125;
            bass_r += bass_r * 0.125;
            while x < self.hullp + 20 + limit {
                bass_l -= self.hull_l[x as usize] * 0.125 * divisor;
                bass_r -= self.hull_r[x as usize] * 0.125 * divisor;
                x += 1;
            }
            self.hull_l[(self.hullp + 40) as usize] = {
                self.hull_l[(self.hullp + 100) as usize] = bass_l;
                self.hull_l[(self.hullp + 100) as usize]
            };
            self.hull_r[(self.hullp + 40) as usize] = {
                self.hull_r[(self.hullp + 100) as usize] = bass_r;
                self.hull_r[(self.hullp + 100) as usize]
            };
            x = self.hullp + 40;
            bass_l = {
                bass_r = 0.0;
                bass_r
            };
            while x < self.hullp + 40 + limit / 2 {
                bass_l += self.hull_l[x as usize] * divisor;
                bass_r += self.hull_r[x as usize] * divisor;
                x += 1;
            }
            bass_l += bass_l * 0.125;
            bass_r += bass_r * 0.125;
            while x < self.hullp + 40 + limit {
                bass_l -= self.hull_l[x as usize] * 0.125 * divisor;
                bass_r -= self.hull_r[x as usize] * 0.125 * divisor;
                x += 1;
            }
            let mut treble_l: f64 = input_sample_l - bass_l;
            input_sample_l = bass_l;
            let mut treble_r: f64 = input_sample_r - bass_r;
            input_sample_r = bass_r;
            let mut slew: f64 = (bass_l - self.pear_b[0] + self.pear_b[1]) * freq_mid * 0.5;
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
            if treble > 0.0 {
                w = treble;
                if w > 1.0 {
                    w = 1.0;
                }
                treble_l = treble_l * (1.0 - w)
                    + f64::sin(treble_l * std::f64::consts::FRAC_PI_2) * treble;
                treble_r = treble_r * (1.0 - w)
                    + f64::sin(treble_r * std::f64::consts::FRAC_PI_2) * treble;
            }
            if treble < 0.0 {
                treble_l = treble_l.clamp(-1.0, 1.0);
                treble_r = treble_r.clamp(-1.0, 1.0);
                w = -treble;
                if w > 1.0 {
                    w = 1.0;
                }
                if treble_l > 0.0 {
                    treble_l = treble_l * (1.0 - w) + (1.0 - f64::cos(treble_l * w)) * (1.0 - w);
                } else {
                    treble_l = treble_l * (1.0 - w) + (-1.0 + f64::cos(-treble_l * w)) * (1.0 - w);
                }
                if treble_r > 0.0 {
                    treble_r = treble_r * (1.0 - w) + (1.0 - f64::cos(treble_r * w)) * (1.0 - w);
                } else {
                    treble_r = treble_r * (1.0 - w) + (-1.0 + f64::cos(-treble_r * w)) * (1.0 - w);
                }
            }
            mid_l = mid_l.clamp(-1.0, 1.0);
            mid_r = mid_r.clamp(-1.0, 1.0);
            if mid > 0.0 {
                w = mid;
                if w > 1.0 {
                    w = 1.0;
                }
                mid_l = mid_l * (1.0 - w) + f64::sin(mid_l * std::f64::consts::FRAC_PI_2) * mid;
                mid_r = mid_r * (1.0 - w) + f64::sin(mid_r * std::f64::consts::FRAC_PI_2) * mid;
            }
            if mid < 0.0 {
                w = -mid;
                if w > 1.0 {
                    w = 1.0;
                }
                if mid_l > 0.0 {
                    mid_l = mid_l * (1.0 - w) + (1.0 - f64::cos(mid_l * w)) * (1.0 - w);
                } else {
                    mid_l = mid_l * (1.0 - w) + (-1.0 + f64::cos(-mid_l * w)) * (1.0 - w);
                }
                if mid_r > 0.0 {
                    mid_r = mid_r * (1.0 - w) + (1.0 - f64::cos(mid_r * w)) * (1.0 - w);
                } else {
                    mid_r = mid_r * (1.0 - w) + (-1.0 + f64::cos(-mid_r * w)) * (1.0 - w);
                }
            }
            bass_l = bass_l.clamp(-1.0, 1.0);
            bass_r = bass_r.clamp(-1.0, 1.0);
            if bass > 0.0 {
                w = bass;
                if w > 1.0 {
                    w = 1.0;
                }
                bass_l = bass_l * (1.0 - w) + f64::sin(bass_l * std::f64::consts::FRAC_PI_2) * bass;
                bass_r = bass_r * (1.0 - w) + f64::sin(bass_r * std::f64::consts::FRAC_PI_2) * bass;
            }
            if bass < 0.0 {
                w = -bass;
                if w > 1.0 {
                    w = 1.0;
                }
                if bass_l > 0.0 {
                    bass_l = bass_l * (1.0 - w) + (1.0 - f64::cos(bass_l * w)) * (1.0 - w);
                } else {
                    bass_l = bass_l * (1.0 - w) + (-1.0 + f64::cos(-bass_l * w)) * (1.0 - w);
                }
                if bass_r > 0.0 {
                    bass_r = bass_r * (1.0 - w) + (1.0 - f64::cos(bass_r * w)) * (1.0 - w);
                } else {
                    bass_r = bass_r * (1.0 - w) + (-1.0 + f64::cos(-bass_r * w)) * (1.0 - w);
                }
            }
            input_sample_l = (bass_l + mid_l + treble_l) * gain_l * gain;
            input_sample_r = (bass_r + mid_r + treble_r) * gain_r * gain;
            let mut sub_sample_l: f64 = input_sample_l * sub_trim;
            let mut sub_sample_r: f64 = input_sample_r * sub_trim;
            sub_sample_l = crate::math::bass_stage(&mut self.sub_al, sub_sample_l);
            sub_sample_r = crate::math::bass_stage(&mut self.sub_ar, sub_sample_r);
            sub_sample_l = crate::math::bass_stage(&mut self.sub_bl, sub_sample_l);
            sub_sample_r = crate::math::bass_stage(&mut self.sub_br, sub_sample_r);
            sub_sample_l = crate::math::bass_stage(&mut self.sub_cl, sub_sample_l);
            sub_sample_r = crate::math::bass_stage(&mut self.sub_cr, sub_sample_r);
            sub_sample_l = sub_sample_l.clamp(-0.25, 0.25);
            sub_sample_r = sub_sample_r.clamp(-0.25, 0.25);
            input_sample_l += sub_sample_l * 16.0;
            input_sample_r += sub_sample_r * 16.0;
            input_sample_l = input_sample_l.clamp(-1.097, 1.097);
            input_sample_r = input_sample_r.clamp(-1.097, 1.097);
            input_sample_l = f64::sin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                })
                * 0.8
                + f64::sin(input_sample_l) * 0.2;
            input_sample_r = f64::sin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                })
                * 0.8
                + f64::sin(input_sample_r) * 0.2;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
