//! Hull2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Hull2",
    "rshulm",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    hull_l: Box<[f64]>,
    hull_r: Box<[f64]>,
    hullp: i32,
    hullb_l: [f64; 5],
    hullb_r: [f64; 5],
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
            hull_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.hull_l), 0.0, 225),
            hull_r: crate::buffer(old.map(|s| &mut s.hull_r), 0.0, 225),
            hullp: 1,
            hullb_l: [0.0; 5],
            hullb_r: [0.0; 5],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_treble, control_mid, control_bass] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        let treble = f64::from(control_treble) * 2.0;
        let mid = f64::from(control_mid) * 2.0;
        let bass = f64::from(control_bass) * 2.0;
        let iir_amount: f64 = 0.125 / f64::from(cycle_end);
        let limit: i32 = i32::wrapping_mul(4, cycle_end);
        let divisor: f64 = 2.0 / f64::from(limit);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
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
            let mut mid_sample_l: f64 = 0.0;
            let mut mid_sample_r: f64 = 0.0;
            while x < self.hullp + limit / 2 {
                mid_sample_l += self.hull_l[x as usize] * divisor;
                mid_sample_r += self.hull_r[x as usize] * divisor;
                x += 1;
            }
            mid_sample_l += mid_sample_l * 0.125;
            mid_sample_r += mid_sample_r * 0.125;
            while x < self.hullp + limit {
                mid_sample_l -= self.hull_l[x as usize] * 0.125 * divisor;
                mid_sample_r -= self.hull_r[x as usize] * 0.125 * divisor;
                x += 1;
            }
            self.hull_l[(self.hullp + 20) as usize] = {
                self.hull_l[(self.hullp + 80) as usize] = mid_sample_l;
                self.hull_l[(self.hullp + 80) as usize]
            };
            self.hull_r[(self.hullp + 20) as usize] = {
                self.hull_r[(self.hullp + 80) as usize] = mid_sample_r;
                self.hull_r[(self.hullp + 80) as usize]
            };
            x = self.hullp + 20;
            mid_sample_l = {
                mid_sample_r = 0.0;
                mid_sample_r
            };
            while x < self.hullp + 20 + limit / 2 {
                mid_sample_l += self.hull_l[x as usize] * divisor;
                mid_sample_r += self.hull_r[x as usize] * divisor;
                x += 1;
            }
            mid_sample_l += mid_sample_l * 0.125;
            mid_sample_r += mid_sample_r * 0.125;
            while x < self.hullp + 20 + limit {
                mid_sample_l -= self.hull_l[x as usize] * 0.125 * divisor;
                mid_sample_r -= self.hull_r[x as usize] * 0.125 * divisor;
                x += 1;
            }
            self.hull_l[(self.hullp + 40) as usize] = {
                self.hull_l[(self.hullp + 100) as usize] = mid_sample_l;
                self.hull_l[(self.hullp + 100) as usize]
            };
            self.hull_r[(self.hullp + 40) as usize] = {
                self.hull_r[(self.hullp + 100) as usize] = mid_sample_r;
                self.hull_r[(self.hullp + 100) as usize]
            };
            x = self.hullp + 40;
            mid_sample_l = {
                mid_sample_r = 0.0;
                mid_sample_r
            };
            while x < self.hullp + 40 + limit / 2 {
                mid_sample_l += self.hull_l[x as usize] * divisor;
                mid_sample_r += self.hull_r[x as usize] * divisor;
                x += 1;
            }
            mid_sample_l += mid_sample_l * 0.125;
            mid_sample_r += mid_sample_r * 0.125;
            while x < self.hullp + 40 + limit {
                mid_sample_l -= self.hull_l[x as usize] * 0.125 * divisor;
                mid_sample_r -= self.hull_r[x as usize] * 0.125 * divisor;
                x += 1;
            }
            let treble_sample_l: f64 = dry_sample_l - mid_sample_l;
            let treble_sample_r: f64 = dry_sample_r - mid_sample_r;
            let mut bass_sample_l: f64 = mid_sample_l;
            let mut bass_sample_r: f64 = mid_sample_r;
            x = 0;
            while x < 3 {
                self.hullb_l[x as usize] =
                    self.hullb_l[x as usize] * (1.0 - iir_amount) + bass_sample_l * iir_amount;
                self.hullb_r[x as usize] =
                    self.hullb_r[x as usize] * (1.0 - iir_amount) + bass_sample_r * iir_amount;
                if f64::abs(self.hullb_l[x as usize]) < 1.18e-37 {
                    self.hullb_l[x as usize] = 0.0;
                }
                if f64::abs(self.hullb_r[x as usize]) < 1.18e-37 {
                    self.hullb_r[x as usize] = 0.0;
                }
                bass_sample_l = self.hullb_l[x as usize];
                bass_sample_r = self.hullb_r[x as usize];
                x += 1;
            }
            mid_sample_l -= bass_sample_l;
            mid_sample_r -= bass_sample_r;
            input_sample_l = bass_sample_l * bass + mid_sample_l * mid + treble_sample_l * treble;
            input_sample_r = bass_sample_r * bass + mid_sample_r * mid + treble_sample_r * treble;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
