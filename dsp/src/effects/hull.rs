//! Hull · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Hull",
    "rshull",
    &[
        Parameter::new("Freq", 0.0),
        Parameter::new("Bright", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    b_l: Box<[f64]>,
    b_r: Box<[f64]>,
    b_pointer: i32,
    c_l: [f64; 105],
    c_r: [f64; 105],
    c_pointer: i32,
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
            b_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_l), 0.0, 4005),
            b_r: crate::buffer(old.map(|s| &mut s.b_r), 0.0, 4005),
            b_pointer: 1,
            c_l: [0.0; 105],
            c_r: [0.0; 105],
            c_pointer: 1,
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
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freq, control_bright] = params;
        let mut overallscale: f64 = 1.0;
        overallscale /= 96000.0;
        overallscale *= sample_rate;
        if overallscale > 1.0 {
            overallscale = 1.0;
        }
        let hull_setting = f64::powf(f64::from(control_freq), 3.0) * overallscale;
        let limit_a: i32 = (hull_setting * 2000.0 + 1.0) as i32;
        let divisor_a: f64 = 1.0 / f64::from(limit_a);
        let limit_b: i32 = (hull_setting * 1000.0 + 1.0) as i32;
        let divisor_b: f64 = 1.0 / f64::from(limit_b);
        let limit_c: i32 = (f64::sqrt(hull_setting * 2000.0) + 1.0) as i32;
        let divisor_c: f64 = 1.0 / f64::from(limit_c);
        let wet: f64 = -(f64::from(control_bright) * 2.0 - 1.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.b_pointer -= 1;
            if self.b_pointer < 0 {
                self.b_pointer = i32::wrapping_add(self.b_pointer, 2000);
            }
            self.b_l[self.b_pointer as usize] = {
                self.b_l[(self.b_pointer + 2000) as usize] = input_sample_l;
                self.b_l[(self.b_pointer + 2000) as usize]
            };
            self.b_r[self.b_pointer as usize] = {
                self.b_r[(self.b_pointer + 2000) as usize] = input_sample_r;
                self.b_r[(self.b_pointer + 2000) as usize]
            };
            let mut x: i32 = self.b_pointer;
            let mut long_average_l: f64 = 0.0;
            let mut long_average_r: f64 = 0.0;
            let mut short_average_l: f64 = 0.0;
            let mut short_average_r: f64 = 0.0;
            while x < self.b_pointer + limit_b {
                short_average_l += self.b_l[x as usize];
                short_average_r += self.b_r[x as usize];
                long_average_l += self.b_l[x as usize];
                long_average_r += self.b_r[x as usize];
                x += 1;
            }
            while x < self.b_pointer + limit_a {
                long_average_l += self.b_l[x as usize];
                long_average_r += self.b_r[x as usize];
                x += 1;
            }
            long_average_l *= divisor_a;
            long_average_r *= divisor_a;
            short_average_l *= divisor_b;
            short_average_r *= divisor_b;
            self.c_pointer -= 1;
            if self.c_pointer < 0 {
                self.c_pointer = i32::wrapping_add(self.c_pointer, 50);
            }
            self.c_l[self.c_pointer as usize] = {
                self.c_l[(self.c_pointer + 50) as usize] =
                    short_average_l + (short_average_l - long_average_l);
                self.c_l[(self.c_pointer + 50) as usize]
            };
            self.c_r[self.c_pointer as usize] = {
                self.c_r[(self.c_pointer + 50) as usize] =
                    short_average_r + (short_average_r - long_average_r);
                self.c_r[(self.c_pointer + 50) as usize]
            };
            x = self.c_pointer;
            let mut shortest_average_l: f64 = 0.0;
            let mut shortest_average_r: f64 = 0.0;
            while x < self.c_pointer + limit_c {
                shortest_average_l += self.c_l[x as usize];
                shortest_average_r += self.c_r[x as usize];
                x += 1;
            }
            shortest_average_l *= divisor_c;
            shortest_average_r *= divisor_c;
            if wet > 0.0 {
                input_sample_l = shortest_average_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = shortest_average_r * wet + dry_sample_r * (1.0 - wet);
            } else {
                input_sample_l = (input_sample_l - shortest_average_l) * f64::abs(wet)
                    + dry_sample_l * (1.0 + wet);
                input_sample_r = (input_sample_r - shortest_average_r) * f64::abs(wet)
                    + dry_sample_r * (1.0 + wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
