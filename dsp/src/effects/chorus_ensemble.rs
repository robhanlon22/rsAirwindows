//! ChorusEnsemble · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChorusEnsemble",
    "rschen",
    &[
        Parameter::new("Speed", 0.5),
        Parameter::new("Range", 0.5),
        Parameter::new("Dry/Wet", 0.8),
    ],
);

const TOTALSAMPLES: i32 = 16386;
#[derive(Debug)]
struct State {
    d_l: Box<[f32]>,
    d_r: Box<[f32]>,
    sweep: f64,
    gcount: i32,
    air_prev_l: f64,
    air_even_l: f64,
    air_odd_l: f64,
    air_factor_l: f64,
    air_prev_r: f64,
    air_even_r: f64,
    air_odd_r: f64,
    air_factor_r: f64,
    fp_flip: bool,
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
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 16386),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 16386),
            sweep: 0.0,
            gcount: 0,
            air_prev_l: 0.0,
            air_even_l: 0.0,
            air_odd_l: 0.0,
            air_factor_l: 0.0,
            air_prev_r: 0.0,
            air_even_r: 0.0,
            air_odd_r: 0.0,
            air_factor_r: 0.0,
            fp_flip: false,
            noise: crate::noise::Stereo::default(),
        };
        state.sweep = std::f64::consts::PI / 2.0;
        state.fp_flip = true;
        state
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
        let &[control_speed, control_range, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut speed = f64::powf(f64::from(control_speed), 3.0) * 0.001;
        speed *= overallscale;
        let loop_limit: i32 = (f64::from(TOTALSAMPLES) * 0.499) as i32;
        let mut count: i32;
        let range = f64::powf(f64::from(control_range), 3.0) * f64::from(loop_limit) * 0.12;
        let wet = f64::from(control_dry_wet);
        let modulation: f64 = range * wet;
        let tupi: f64 = std::f64::consts::PI * 2.0;
        let mut offset: f64;
        let mut start: [f64; 4] = [0.0; 4];
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        start[0] = range;
        start[1] = range * 2.0;
        start[2] = range * 3.0;
        start[3] = range * 4.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            self.air_factor_l = self.air_prev_l - input_sample_l;
            if self.fp_flip {
                self.air_even_l += self.air_factor_l;
                self.air_odd_l -= self.air_factor_l;
                self.air_factor_l = self.air_even_l;
            } else {
                self.air_odd_l += self.air_factor_l;
                self.air_even_l -= self.air_factor_l;
                self.air_factor_l = self.air_odd_l;
            }
            self.air_odd_l = (self.air_odd_l - (self.air_odd_l - self.air_even_l) / 256.0) / 1.0001;
            self.air_even_l =
                (self.air_even_l - (self.air_even_l - self.air_odd_l) / 256.0) / 1.0001;
            self.air_prev_l = input_sample_l;
            input_sample_l += self.air_factor_l * wet;
            self.air_factor_r = self.air_prev_r - input_sample_r;
            if self.fp_flip {
                self.air_even_r += self.air_factor_r;
                self.air_odd_r -= self.air_factor_r;
                self.air_factor_r = self.air_even_r;
            } else {
                self.air_odd_r += self.air_factor_r;
                self.air_even_r -= self.air_factor_r;
                self.air_factor_r = self.air_odd_r;
            }
            self.air_odd_r = (self.air_odd_r - (self.air_odd_r - self.air_even_r) / 256.0) / 1.0001;
            self.air_even_r =
                (self.air_even_r - (self.air_even_r - self.air_odd_r) / 256.0) / 1.0001;
            self.air_prev_r = input_sample_r;
            input_sample_r += self.air_factor_r * wet;
            if self.gcount < 1 || self.gcount > loop_limit {
                self.gcount = loop_limit;
            }
            count = self.gcount;
            self.d_l[(count + loop_limit) as usize] = {
                self.d_l[count as usize] = input_sample_l as f32;
                self.d_l[count as usize]
            };
            self.d_r[(count + loop_limit) as usize] = {
                self.d_r[count as usize] = input_sample_r as f32;
                self.d_r[count as usize]
            };
            self.gcount -= 1;
            offset = start[0] + modulation * f64::sin(self.sweep);
            count = self.gcount + f64::floor(offset) as i32;
            input_sample_l =
                f64::from(self.d_l[count as usize]) * (1.0 - (offset - f64::floor(offset)));
            input_sample_l += f64::from(self.d_l[(count + 1) as usize]);
            input_sample_l +=
                f64::from(self.d_l[(count + 2) as usize]) * (offset - f64::floor(offset));
            input_sample_l -= f64::from(
                (self.d_l[count as usize]
                    - self.d_l[(count + 1) as usize]
                    - (self.d_l[(count + 1) as usize] - self.d_l[(count + 2) as usize]))
                    / 50.0f32,
            );
            input_sample_r =
                f64::from(self.d_r[count as usize]) * (1.0 - (offset - f64::floor(offset)));
            input_sample_r += f64::from(self.d_r[(count + 1) as usize]);
            input_sample_r +=
                f64::from(self.d_r[(count + 2) as usize]) * (offset - f64::floor(offset));
            input_sample_r -= f64::from(
                (self.d_r[count as usize]
                    - self.d_r[(count + 1) as usize]
                    - (self.d_r[(count + 1) as usize] - self.d_r[(count + 2) as usize]))
                    / 50.0f32,
            );
            offset = start[1] + modulation * f64::sin(self.sweep + 1.0);
            count = self.gcount + f64::floor(offset) as i32;
            input_sample_l +=
                f64::from(self.d_l[count as usize]) * (1.0 - (offset - f64::floor(offset)));
            input_sample_l += f64::from(self.d_l[(count + 1) as usize]);
            input_sample_l +=
                f64::from(self.d_l[(count + 2) as usize]) * (offset - f64::floor(offset));
            input_sample_l -= f64::from(
                (self.d_l[count as usize]
                    - self.d_l[(count + 1) as usize]
                    - (self.d_l[(count + 1) as usize] - self.d_l[(count + 2) as usize]))
                    / 50.0f32,
            );
            input_sample_r +=
                f64::from(self.d_r[count as usize]) * (1.0 - (offset - f64::floor(offset)));
            input_sample_r += f64::from(self.d_r[(count + 1) as usize]);
            input_sample_r +=
                f64::from(self.d_r[(count + 2) as usize]) * (offset - f64::floor(offset));
            input_sample_r -= f64::from(
                (self.d_r[count as usize]
                    - self.d_r[(count + 1) as usize]
                    - (self.d_r[(count + 1) as usize] - self.d_r[(count + 2) as usize]))
                    / 50.0f32,
            );
            offset = start[2] + modulation * f64::sin(self.sweep + 2.0);
            count = self.gcount + f64::floor(offset) as i32;
            input_sample_l +=
                f64::from(self.d_l[count as usize]) * (1.0 - (offset - f64::floor(offset)));
            input_sample_l += f64::from(self.d_l[(count + 1) as usize]);
            input_sample_l +=
                f64::from(self.d_l[(count + 2) as usize]) * (offset - f64::floor(offset));
            input_sample_l -= f64::from(
                (self.d_l[count as usize]
                    - self.d_l[(count + 1) as usize]
                    - (self.d_l[(count + 1) as usize] - self.d_l[(count + 2) as usize]))
                    / 50.0f32,
            );
            input_sample_r +=
                f64::from(self.d_r[count as usize]) * (1.0 - (offset - f64::floor(offset)));
            input_sample_r += f64::from(self.d_r[(count + 1) as usize]);
            input_sample_r +=
                f64::from(self.d_r[(count + 2) as usize]) * (offset - f64::floor(offset));
            input_sample_r -= f64::from(
                (self.d_r[count as usize]
                    - self.d_r[(count + 1) as usize]
                    - (self.d_r[(count + 1) as usize] - self.d_r[(count + 2) as usize]))
                    / 50.0f32,
            );
            offset = start[3] + modulation * f64::sin(self.sweep + 3.0);
            count = self.gcount + f64::floor(offset) as i32;
            input_sample_l +=
                f64::from(self.d_l[count as usize]) * (1.0 - (offset - f64::floor(offset)));
            input_sample_l += f64::from(self.d_l[(count + 1) as usize]);
            input_sample_l +=
                f64::from(self.d_l[(count + 2) as usize]) * (offset - f64::floor(offset));
            input_sample_l -= f64::from(
                (self.d_l[count as usize]
                    - self.d_l[(count + 1) as usize]
                    - (self.d_l[(count + 1) as usize] - self.d_l[(count + 2) as usize]))
                    / 50.0f32,
            );
            input_sample_r +=
                f64::from(self.d_r[count as usize]) * (1.0 - (offset - f64::floor(offset)));
            input_sample_r += f64::from(self.d_r[(count + 1) as usize]);
            input_sample_r +=
                f64::from(self.d_r[(count + 2) as usize]) * (offset - f64::floor(offset));
            input_sample_r -= f64::from(
                (self.d_r[count as usize]
                    - self.d_r[(count + 1) as usize]
                    - (self.d_r[(count + 1) as usize] - self.d_r[(count + 2) as usize]))
                    / 50.0f32,
            );
            input_sample_l *= 0.125;
            input_sample_r *= 0.125;
            self.sweep += speed;
            if self.sweep > tupi {
                self.sweep -= tupi;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.fp_flip = !self.fp_flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
