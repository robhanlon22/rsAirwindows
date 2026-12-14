//! PurestEcho · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestEcho",
    "rspech",
    &[
        Parameter::new("Time", 1.0),
        Parameter::new("Tap 1", 1.0),
        Parameter::new("Tap 2", 0.0),
        Parameter::new("Tap 3", 0.0),
        Parameter::new("Tap 4", 0.0),
    ],
);

const TOTALSAMPLES: i32 = 65535;
#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    gcount: i32,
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
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 65535),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 65535),
            gcount: 0,
            noise: crate::noise::Stereo::default(),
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
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_time, control_tap_1, control_tap_2, control_tap_3, control_tap_4] = params;
        let loop_limit: i32 = (f64::from(TOTALSAMPLES) * 0.499) as i32;
        let time = f64::powf(f64::from(control_time), 2.0) * 0.999;
        let tap1 = f64::from(control_tap_1);
        let tap2 = f64::from(control_tap_2);
        let tap3 = f64::from(control_tap_3);
        let tap4 = f64::from(control_tap_4);
        let gain_trim: f64 = 1.0 / (1.0 + tap1 + tap2 + tap3 + tap4);
        let taps_trim: f64 = gain_trim * 0.5;
        let position1: i32 = (f64::from(loop_limit) * time * 0.25) as i32;
        let position2: i32 = (f64::from(loop_limit) * time * 0.5) as i32;
        let position3: i32 = (f64::from(loop_limit) * time * 0.75) as i32;
        let position4: i32 = (f64::from(loop_limit) * time) as i32;
        let mut vol_after1: f64 = f64::from(loop_limit) * time * 0.25 - f64::from(position1);
        let mut vol_after2: f64 = f64::from(loop_limit) * time * 0.5 - f64::from(position2);
        let mut vol_after3: f64 = f64::from(loop_limit) * time * 0.75 - f64::from(position3);
        let mut vol_after4: f64 = f64::from(loop_limit) * time - f64::from(position4);
        let vol_before1: f64 = (1.0 - vol_after1) * tap1;
        let vol_before2: f64 = (1.0 - vol_after2) * tap2;
        let vol_before3: f64 = (1.0 - vol_after3) * tap3;
        let vol_before4: f64 = (1.0 - vol_after4) * tap4;
        vol_after1 *= tap1;
        vol_after2 *= tap2;
        vol_after3 *= tap3;
        vol_after4 *= tap4;
        let mut one_before1: i32 = position1 - 1;
        let mut one_before2: i32 = position2 - 1;
        let mut one_before3: i32 = position3 - 1;
        let mut one_before4: i32 = position4 - 1;
        if one_before1 < 0 {
            one_before1 = 0;
        }
        if one_before2 < 0 {
            one_before2 = 0;
        }
        if one_before3 < 0 {
            one_before3 = 0;
        }
        if one_before4 < 0 {
            one_before4 = 0;
        }
        let one_after1: i32 = position1 + 1;
        let one_after2: i32 = position2 + 1;
        let one_after3: i32 = position3 + 1;
        let one_after4: i32 = position4 + 1;
        let mut delays_buffer_l: f64;
        let mut delays_buffer_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if self.gcount < 0 || self.gcount > loop_limit {
                self.gcount = loop_limit;
            }
            self.d_l[(self.gcount + loop_limit) as usize] = {
                self.d_l[self.gcount as usize] = input_sample_l * taps_trim;
                self.d_l[self.gcount as usize]
            };
            self.d_r[(self.gcount + loop_limit) as usize] = {
                self.d_r[self.gcount as usize] = input_sample_r * taps_trim;
                self.d_r[self.gcount as usize]
            };
            delays_buffer_l = self.d_l[(self.gcount + one_before4) as usize] * vol_before4;
            delays_buffer_l += self.d_l[(self.gcount + one_after4) as usize] * vol_after4;
            delays_buffer_l += self.d_l[(self.gcount + one_before3) as usize] * vol_before3;
            delays_buffer_l += self.d_l[(self.gcount + one_after3) as usize] * vol_after3;
            delays_buffer_l += self.d_l[(self.gcount + one_before2) as usize] * vol_before2;
            delays_buffer_l += self.d_l[(self.gcount + one_after2) as usize] * vol_after2;
            delays_buffer_l += self.d_l[(self.gcount + one_before1) as usize] * vol_before1;
            delays_buffer_l += self.d_l[(self.gcount + one_after1) as usize] * vol_after1;
            delays_buffer_r = self.d_r[(self.gcount + one_before4) as usize] * vol_before4;
            delays_buffer_r += self.d_r[(self.gcount + one_after4) as usize] * vol_after4;
            delays_buffer_r += self.d_r[(self.gcount + one_before3) as usize] * vol_before3;
            delays_buffer_r += self.d_r[(self.gcount + one_after3) as usize] * vol_after3;
            delays_buffer_r += self.d_r[(self.gcount + one_before2) as usize] * vol_before2;
            delays_buffer_r += self.d_r[(self.gcount + one_after2) as usize] * vol_after2;
            delays_buffer_r += self.d_r[(self.gcount + one_before1) as usize] * vol_before1;
            delays_buffer_r += self.d_r[(self.gcount + one_after1) as usize] * vol_after1;
            delays_buffer_l += self.d_l[(self.gcount + position4) as usize] * tap4;
            delays_buffer_l += self.d_l[(self.gcount + position3) as usize] * tap3;
            delays_buffer_l += self.d_l[(self.gcount + position2) as usize] * tap2;
            delays_buffer_l += self.d_l[(self.gcount + position1) as usize] * tap1;
            delays_buffer_r += self.d_r[(self.gcount + position4) as usize] * tap4;
            delays_buffer_r += self.d_r[(self.gcount + position3) as usize] * tap3;
            delays_buffer_r += self.d_r[(self.gcount + position2) as usize] * tap2;
            delays_buffer_r += self.d_r[(self.gcount + position1) as usize] * tap1;
            input_sample_l = input_sample_l * gain_trim + delays_buffer_l;
            input_sample_r = input_sample_r * gain_trim + delays_buffer_r;
            self.gcount -= 1;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
