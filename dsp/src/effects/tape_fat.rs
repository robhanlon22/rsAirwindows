//! TapeFat · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeFat",
    "rstayp",
    &[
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
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0, 258),
            p_r: crate::buffer(old.map(|s| &mut s.p_r), 0, 258),
            gcount: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_lean_ft, control_depth] = params;
        let leanfat = f64::from(control_lean_ft) * 2.0 - 1.0;
        let wet = f64::abs(leanfat);
        let fatness: i32 = f64::floor(f64::from(control_depth) * 29.0 + 3.0) as i32;
        let mut floattotal_l: f64;
        let mut floattotal_r: f64;
        let mut sumtotal_l: i32;
        let mut sumtotal_r: i32;
        let mut count: i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.gcount < 0 || self.gcount > 128 {
                self.gcount = 128;
            }
            count = self.gcount;
            self.p_l[(count + 128) as usize] = {
                self.p_l[count as usize] = {
                    sumtotal_l = (input_sample_l * 8388608.0) as i32;
                    sumtotal_l
                };
                self.p_l[count as usize]
            };
            self.p_r[(count + 128) as usize] = {
                self.p_r[count as usize] = {
                    sumtotal_r = (input_sample_r * 8388608.0) as i32;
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
            floattotal_l *= wet;
            floattotal_r *= wet;
            if leanfat < 0.0 {
                input_sample_l -= floattotal_l;
                input_sample_r -= floattotal_r;
            } else {
                input_sample_l = input_sample_l * (1.0 - wet) + floattotal_l;
                input_sample_r = input_sample_r * (1.0 - wet) + floattotal_r;
            }
            self.gcount -= 1;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
