//! PodcastDeluxe · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PodcastDeluxe", "rspodd", &[Parameter::new("Boost", 0.5)]);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    d1_l: Box<[f64]>,
    d2_l: Box<[f64]>,
    d3_l: Box<[f64]>,
    d4_l: Box<[f64]>,
    d5_l: Box<[f64]>,
    c1_l: f64,
    c2_l: f64,
    c3_l: f64,
    c4_l: f64,
    c5_l: f64,
    last_sample_l: f64,
    d1_r: Box<[f64]>,
    d2_r: Box<[f64]>,
    d3_r: Box<[f64]>,
    d4_r: Box<[f64]>,
    d5_r: Box<[f64]>,
    tap1: i32,
    tap2: i32,
    tap3: i32,
    tap4: i32,
    tap5: i32,
    maxdelay1: i32,
    maxdelay2: i32,
    maxdelay3: i32,
    maxdelay4: i32,
    maxdelay5: i32,
    c1_r: f64,
    c2_r: f64,
    c3_r: f64,
    c4_r: f64,
    c5_r: f64,
    last_sample_r: f64,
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
            d1_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d1_l), 0.0, 503),
            d2_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d2_l), 0.0, 503),
            d3_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d3_l), 0.0, 503),
            d4_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d4_l), 0.0, 503),
            d5_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d5_l), 0.0, 503),
            c1_l: 2.0,
            c2_l: 2.0,
            c3_l: 2.0,
            c4_l: 2.0,
            c5_l: 2.0,
            last_sample_l: 0.0,
            d1_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.d1_r), 0.0, 503),
            d2_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.d2_r), 0.0, 503),
            d3_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.d3_r), 0.0, 503),
            d4_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.d4_r), 0.0, 503),
            d5_r: crate::buffer(old.map(|s| &mut s.d5_r), 0.0, 503),
            tap1: 1,
            tap2: 1,
            tap3: 1,
            tap4: 1,
            tap5: 1,
            maxdelay1: 9001,
            maxdelay2: 9001,
            maxdelay3: 9001,
            maxdelay4: 9001,
            maxdelay5: 9001,
            c1_r: 2.0,
            c2_r: 2.0,
            c3_r: 2.0,
            c4_r: 2.0,
            c5_r: 2.0,
            last_sample_r: 0.0,
        }
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut allpasstemp: i32;
        let outallpass: f64 = 0.6180339887498949;
        let compress: f64 = 1.0 + f64::powf(f64::from(control_boost) * 0.8, 2.0);
        let mut speed1: f64 = 128.0 / f64::powf(compress, 2.0);
        speed1 *= overallscale;
        let speed2: f64 = speed1 * 1.4;
        let speed3: f64 = speed2 * 1.5;
        let speed4: f64 = speed3 * 1.6;
        let speed5: f64 = speed4 * 1.7;
        self.maxdelay1 = (23.0 * overallscale) as i32;
        self.maxdelay2 = (19.0 * overallscale) as i32;
        self.maxdelay3 = (17.0 * overallscale) as i32;
        self.maxdelay4 = (13.0 * overallscale) as i32;
        self.maxdelay5 = (11.0 * overallscale) as i32;
        let refclip: f64 = 0.999;
        let softness: f64 = 0.435;
        let invsoft: f64 = 0.56;
        let outsoft: f64 = 0.545;
        let mut trigger: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            allpasstemp = self.tap1 - 1;
            if allpasstemp < 0 || allpasstemp > self.maxdelay1 {
                allpasstemp = self.maxdelay1;
            }
            input_sample_l -= self.d1_l[allpasstemp as usize] * outallpass;
            self.d1_l[self.tap1 as usize] = input_sample_l;
            input_sample_l *= outallpass;
            input_sample_l += self.d1_l[allpasstemp as usize];
            input_sample_r -= self.d1_r[allpasstemp as usize] * outallpass;
            self.d1_r[self.tap1 as usize] = input_sample_r;
            input_sample_r *= outallpass;
            input_sample_r += self.d1_r[allpasstemp as usize];
            self.tap1 -= 1;
            if self.tap1 < 0 || self.tap1 > self.maxdelay1 {
                self.tap1 = self.maxdelay1;
            }
            input_sample_l *= self.c1_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c1_l += trigger / speed5;
            if self.c1_l > compress {
                self.c1_l = compress;
            }
            input_sample_r *= self.c1_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c1_r += trigger / speed5;
            if self.c1_r > compress {
                self.c1_r = compress;
            }
            allpasstemp = self.tap2 - 1;
            if allpasstemp < 0 || allpasstemp > self.maxdelay2 {
                allpasstemp = self.maxdelay2;
            }
            input_sample_l -= self.d2_l[allpasstemp as usize] * outallpass;
            self.d2_l[self.tap2 as usize] = input_sample_l;
            input_sample_l *= outallpass;
            input_sample_l += self.d2_l[allpasstemp as usize];
            input_sample_r -= self.d2_r[allpasstemp as usize] * outallpass;
            self.d2_r[self.tap2 as usize] = input_sample_r;
            input_sample_r *= outallpass;
            input_sample_r += self.d2_r[allpasstemp as usize];
            self.tap2 -= 1;
            if self.tap2 < 0 || self.tap2 > self.maxdelay2 {
                self.tap2 = self.maxdelay2;
            }
            input_sample_l *= self.c2_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c2_l += trigger / speed4;
            if self.c2_l > compress {
                self.c2_l = compress;
            }
            input_sample_r *= self.c2_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c2_r += trigger / speed4;
            if self.c2_r > compress {
                self.c2_r = compress;
            }
            allpasstemp = self.tap3 - 1;
            if allpasstemp < 0 || allpasstemp > self.maxdelay3 {
                allpasstemp = self.maxdelay3;
            }
            input_sample_l -= self.d3_l[allpasstemp as usize] * outallpass;
            self.d3_l[self.tap3 as usize] = input_sample_l;
            input_sample_l *= outallpass;
            input_sample_l += self.d3_l[allpasstemp as usize];
            input_sample_r -= self.d3_r[allpasstemp as usize] * outallpass;
            self.d3_r[self.tap3 as usize] = input_sample_r;
            input_sample_r *= outallpass;
            input_sample_r += self.d3_r[allpasstemp as usize];
            self.tap3 -= 1;
            if self.tap3 < 0 || self.tap3 > self.maxdelay3 {
                self.tap3 = self.maxdelay3;
            }
            input_sample_l *= self.c3_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c3_l += trigger / speed3;
            if self.c3_l > compress {
                self.c3_l = compress;
            }
            input_sample_r *= self.c3_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c3_r += trigger / speed3;
            if self.c3_r > compress {
                self.c3_r = compress;
            }
            allpasstemp = self.tap4 - 1;
            if allpasstemp < 0 || allpasstemp > self.maxdelay4 {
                allpasstemp = self.maxdelay4;
            }
            input_sample_l -= self.d4_l[allpasstemp as usize] * outallpass;
            self.d4_l[self.tap4 as usize] = input_sample_l;
            input_sample_l *= outallpass;
            input_sample_l += self.d4_l[allpasstemp as usize];
            input_sample_r -= self.d4_r[allpasstemp as usize] * outallpass;
            self.d4_r[self.tap4 as usize] = input_sample_r;
            input_sample_r *= outallpass;
            input_sample_r += self.d4_r[allpasstemp as usize];
            self.tap4 -= 1;
            if self.tap4 < 0 || self.tap4 > self.maxdelay4 {
                self.tap4 = self.maxdelay4;
            }
            input_sample_l *= self.c4_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c4_l += trigger / speed2;
            if self.c4_l > compress {
                self.c4_l = compress;
            }
            input_sample_r *= self.c4_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c4_r += trigger / speed2;
            if self.c4_r > compress {
                self.c4_r = compress;
            }
            allpasstemp = self.tap5 - 1;
            if allpasstemp < 0 || allpasstemp > self.maxdelay5 {
                allpasstemp = self.maxdelay5;
            }
            input_sample_l -= self.d5_l[allpasstemp as usize] * outallpass;
            self.d5_l[self.tap5 as usize] = input_sample_l;
            input_sample_l *= outallpass;
            input_sample_l += self.d5_l[allpasstemp as usize];
            input_sample_r -= self.d5_r[allpasstemp as usize] * outallpass;
            self.d5_r[self.tap5 as usize] = input_sample_r;
            input_sample_r *= outallpass;
            input_sample_r += self.d5_r[allpasstemp as usize];
            self.tap5 -= 1;
            if self.tap5 < 0 || self.tap5 > self.maxdelay5 {
                self.tap5 = self.maxdelay5;
            }
            input_sample_l *= self.c5_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c5_l += trigger / speed1;
            if self.c5_l > compress {
                self.c5_l = compress;
            }
            input_sample_r *= self.c5_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c5_r += trigger / speed1;
            if self.c5_r > compress {
                self.c5_r = compress;
            }
            if compress > 1.0 {
                input_sample_l /= compress;
                input_sample_r /= compress;
            }
            if self.last_sample_l >= refclip {
                if input_sample_l < refclip {
                    self.last_sample_l = outsoft + input_sample_l * softness;
                } else {
                    self.last_sample_l = refclip;
                }
            }
            if self.last_sample_l <= -refclip {
                if input_sample_l > -refclip {
                    self.last_sample_l = -outsoft + input_sample_l * softness;
                } else {
                    self.last_sample_l = -refclip;
                }
            }
            if input_sample_l > refclip {
                if self.last_sample_l < refclip {
                    input_sample_l = invsoft + self.last_sample_l * softness;
                } else {
                    input_sample_l = refclip;
                }
            }
            if input_sample_l < -refclip {
                if self.last_sample_l > -refclip {
                    input_sample_l = -invsoft + self.last_sample_l * softness;
                } else {
                    input_sample_l = -refclip;
                }
            }
            if self.last_sample_r >= refclip {
                if input_sample_r < refclip {
                    self.last_sample_r = outsoft + input_sample_r * softness;
                } else {
                    self.last_sample_r = refclip;
                }
            }
            if self.last_sample_r <= -refclip {
                if input_sample_r > -refclip {
                    self.last_sample_r = -outsoft + input_sample_r * softness;
                } else {
                    self.last_sample_r = -refclip;
                }
            }
            if input_sample_r > refclip {
                if self.last_sample_r < refclip {
                    input_sample_r = invsoft + self.last_sample_r * softness;
                } else {
                    input_sample_r = refclip;
                }
            }
            if input_sample_r < -refclip {
                if self.last_sample_r > -refclip {
                    input_sample_r = -invsoft + self.last_sample_r * softness;
                } else {
                    input_sample_r = -refclip;
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
