//! TapeDelay · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeDelay",
    "rstpdl",
    &[
        Parameter::new("Dry", 1.0),
        Parameter::new("Wet", 0.0),
        Parameter::new("Delay", 0.5),
        Parameter::new("Feedbak", 0.0),
        Parameter::new("Lean/Ft", 1.0).linear(-1.0, 1.0),
        Parameter::new("Depth", 0.0)
            .curve(|x| (x * 29.0 + 3.0).floor())
            .unit("taps"),
    ],
);

#[derive(Debug)]
struct State {
    p_l: Box<[i32]>,
    p_r: Box<[i32]>,
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    gcount: i32,
    delay: i32,
    maxdelay: i32,
    chase: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0, 258),
            p_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_r), 0, 258),
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 44100),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 44100),
            gcount: 0,
            delay: 0,
            maxdelay: 0,
            chase: 0,
            noise: crate::noise::Stereo::default(),
        };
        {
            state.delay = 0;
            while state.delay < 44100 {
                state.d_l[state.delay as usize] = 0.0;
                state.d_r[state.delay as usize] = 0.0;
                state.delay += 1;
            }
        }
        state
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_dry, control_wet, control_delay, control_feedbak, control_lean_ft, control_depth] =
            params;
        let dry = f64::powf(f64::from(control_dry), 2.0);
        let wet = f64::powf(f64::from(control_wet), 2.0);
        let targetdelay: i32 = (44000.0f32 * control_delay) as i32;
        let feedback = f64::from(control_feedbak) * 1.3;
        let leanfat = f64::from(control_lean_ft) * 2.0 - 1.0;
        let fatwet = f64::abs(leanfat);
        let fatness: i32 = f64::floor(f64::from(control_depth) * 29.0 + 3.0) as i32;
        let mut count: i32;
        let mut storedelay_l: f64;
        let mut storedelay_r: f64;
        let mut sum_l: f64;
        let mut sum_r: f64;
        let mut floattotal_l: f64;
        let mut floattotal_r: f64;
        let mut sumtotal_l: i32;
        let mut sumtotal_r: i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.gcount < 0 || self.gcount > 128 {
                self.gcount = 128;
            }
            count = self.gcount;
            if self.delay < 0 || self.delay > self.maxdelay {
                self.delay = self.maxdelay;
            }
            sum_l = input_sample_l + self.d_l[self.delay as usize] * feedback;
            sum_r = input_sample_r + self.d_r[self.delay as usize] * feedback;
            self.p_l[(count + 128) as usize] = {
                self.p_l[count as usize] = {
                    sumtotal_l = (sum_l * 8388608.0) as i32;
                    sumtotal_l
                };
                self.p_l[count as usize]
            };
            self.p_r[(count + 128) as usize] = {
                self.p_r[count as usize] = {
                    sumtotal_r = (sum_r * 8388608.0) as i32;
                    sumtotal_r
                };
                self.p_r[count as usize]
            };
            {
                let selector = fatness;
                let mut active = false;
                active |= selector == 32;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 127) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 127) as usize]);
                }
                active |= selector == 31;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 113) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 113) as usize]);
                }
                active |= selector == 30;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 109) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 109) as usize]);
                }
                active |= selector == 29;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 107) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 107) as usize]);
                }
                active |= selector == 28;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 103) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 103) as usize]);
                }
                active |= selector == 27;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 101) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 101) as usize]);
                }
                active |= selector == 26;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 97) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 97) as usize]);
                }
                active |= selector == 25;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 89) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 89) as usize]);
                }
                active |= selector == 24;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 83) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 83) as usize]);
                }
                active |= selector == 23;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 79) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 79) as usize]);
                }
                active |= selector == 22;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 73) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 73) as usize]);
                }
                active |= selector == 21;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 71) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 71) as usize]);
                }
                active |= selector == 20;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 67) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 67) as usize]);
                }
                active |= selector == 19;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 61) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 61) as usize]);
                }
                active |= selector == 18;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 59) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 59) as usize]);
                }
                active |= selector == 17;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 53) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 53) as usize]);
                }
                active |= selector == 16;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 47) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 47) as usize]);
                }
                active |= selector == 15;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 43) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 43) as usize]);
                }
                active |= selector == 14;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 41) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 41) as usize]);
                }
                active |= selector == 13;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 37) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 37) as usize]);
                }
                active |= selector == 12;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 31) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 31) as usize]);
                }
                active |= selector == 11;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 29) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 29) as usize]);
                }
                active |= selector == 10;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 23) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 23) as usize]);
                }
                active |= selector == 9;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 19) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 19) as usize]);
                }
                active |= selector == 8;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 17) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 17) as usize]);
                }
                active |= selector == 7;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 13) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 13) as usize]);
                }
                active |= selector == 6;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 11) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 11) as usize]);
                }
                active |= selector == 5;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 7) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 7) as usize]);
                }
                active |= selector == 4;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 5) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 5) as usize]);
                }
                active |= selector == 3;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 3) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 3) as usize]);
                }
                active |= selector == 2;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 2) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 2) as usize]);
                }
                active |= selector == 1;
                if active {
                    sumtotal_l = i32::wrapping_add(sumtotal_l, self.p_l[(count + 1) as usize]);
                    sumtotal_r = i32::wrapping_add(sumtotal_r, self.p_r[(count + 1) as usize]);
                }
            }
            floattotal_l = f64::from(sumtotal_l / fatness + 1);
            floattotal_r = f64::from(sumtotal_r / fatness + 1);
            floattotal_l /= 8388608.0;
            floattotal_r /= 8388608.0;
            floattotal_l *= fatwet;
            floattotal_r *= fatwet;
            if leanfat < 0.0 {
                storedelay_l = sum_l - floattotal_l;
                storedelay_r = sum_r - floattotal_r;
            } else {
                storedelay_l = sum_l * (1.0 - fatwet) + floattotal_l;
                storedelay_r = sum_r * (1.0 - fatwet) + floattotal_r;
            }
            // The regeneration control intentionally exceeds unity. A short
            // delay can otherwise overflow in one block, before the 24-bit
            // taps can damp it. Bound only the signal written into the loop.
            storedelay_l = storedelay_l.clamp(-4.0, 4.0);
            storedelay_r = storedelay_r.clamp(-4.0, 4.0);
            self.chase =
                i32::wrapping_add(self.chase, i32::wrapping_abs(self.maxdelay - targetdelay));
            if self.chase > 9000 {
                if self.maxdelay > targetdelay {
                    self.d_l[self.delay as usize] = storedelay_l;
                    self.d_r[self.delay as usize] = storedelay_r;
                    self.maxdelay = i32::wrapping_sub(self.maxdelay, 1);
                    self.delay = i32::wrapping_sub(self.delay, 1);
                    if self.delay < 0 {
                        self.delay = self.maxdelay;
                    }
                    self.d_l[self.delay as usize] = storedelay_l;
                    self.d_r[self.delay as usize] = storedelay_r;
                }
                if self.maxdelay < targetdelay {
                    self.maxdelay = i32::wrapping_add(self.maxdelay, 1);
                    self.delay = i32::wrapping_add(self.delay, 1);
                    if self.delay > self.maxdelay {
                        self.delay = 0;
                    }
                    self.d_l[self.delay as usize] = storedelay_l;
                    self.d_r[self.delay as usize] = storedelay_r;
                }
                self.chase = 0;
            } else {
                self.d_l[self.delay as usize] = storedelay_l;
                self.d_r[self.delay as usize] = storedelay_r;
            }
            self.gcount -= 1;
            self.delay -= 1;
            if self.delay < 0 || self.delay > self.maxdelay {
                self.delay = self.maxdelay;
            }
            input_sample_l = input_sample_l * dry + self.d_l[self.delay as usize] * wet;
            input_sample_r = input_sample_r * dry + self.d_r[self.delay as usize] * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
