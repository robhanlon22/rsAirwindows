//! Vibrato · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Vibrato",
    "rsvibr",
    &[
        Parameter::new("Speed", 0.3),
        Parameter::new("Depth", 0.0),
        Parameter::new("FMSpeed", 0.4),
        Parameter::new("FMDepth", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    p_l: Box<[f64]>,
    p_r: Box<[f64]>,
    sweep: f64,
    sweep_b: f64,
    gcount: i32,
    air_prev_l: f64,
    air_even_l: f64,
    air_odd_l: f64,
    air_factor_l: f64,
    air_prev_r: f64,
    air_even_r: f64,
    air_odd_r: f64,
    air_factor_r: f64,
    flip: bool,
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
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0.0, 16386),
            p_r: crate::buffer(old.map(|s| &mut s.p_r), 0.0, 16386),
            sweep: 0.0,
            sweep_b: 0.0,
            gcount: 0,
            air_prev_l: 0.0,
            air_even_l: 0.0,
            air_odd_l: 0.0,
            air_factor_l: 0.0,
            air_prev_r: 0.0,
            air_even_r: 0.0,
            air_odd_r: 0.0,
            air_factor_r: 0.0,
            flip: false,
            noise: crate::noise::Stereo::default(),
        };
        state.sweep = std::f64::consts::PI / 2.0;
        state.sweep_b = std::f64::consts::PI / 2.0;
        state.flip = false;
        state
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
        let &[control_speed, control_depth, control_fm_speed, control_fm_depth, control_inv_wet] =
            params;
        let speed = f64::powf(0.1 + f64::from(control_speed), 6.0);
        let depth = f64::powf(f64::from(control_depth), 3.0) / f64::sqrt(speed) * 4.0;
        let speed_b = f64::powf(0.1 + f64::from(control_fm_speed), 6.0);
        let depth_b = f64::powf(f64::from(control_fm_depth), 3.0) / f64::sqrt(speed_b);
        let tupi: f64 = std::f64::consts::PI * 2.0;
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.air_factor_l = self.air_prev_l - input_sample_l;
            self.air_factor_r = self.air_prev_r - input_sample_r;
            if self.flip {
                self.air_even_l += self.air_factor_l;
                self.air_odd_l -= self.air_factor_l;
                self.air_factor_l = self.air_even_l;
                self.air_even_r += self.air_factor_r;
                self.air_odd_r -= self.air_factor_r;
                self.air_factor_r = self.air_even_r;
            } else {
                self.air_odd_l += self.air_factor_l;
                self.air_even_l -= self.air_factor_l;
                self.air_factor_l = self.air_odd_l;
                self.air_odd_r += self.air_factor_r;
                self.air_even_r -= self.air_factor_r;
                self.air_factor_r = self.air_odd_r;
            }
            self.air_odd_l = (self.air_odd_l - (self.air_odd_l - self.air_even_l) / 256.0) / 1.0001;
            self.air_odd_r = (self.air_odd_r - (self.air_odd_r - self.air_even_r) / 256.0) / 1.0001;
            self.air_even_l =
                (self.air_even_l - (self.air_even_l - self.air_odd_l) / 256.0) / 1.0001;
            self.air_even_r =
                (self.air_even_r - (self.air_even_r - self.air_odd_r) / 256.0) / 1.0001;
            self.air_prev_l = input_sample_l;
            self.air_prev_r = input_sample_r;
            input_sample_l += self.air_factor_l;
            input_sample_r += self.air_factor_r;
            self.flip = !self.flip;
            if self.gcount < 1 || self.gcount > 8192 {
                self.gcount = 8192;
            }
            let mut count: i32 = self.gcount;
            self.p_l[(count + 8192) as usize] = {
                self.p_l[count as usize] = input_sample_l;
                self.p_l[count as usize]
            };
            self.p_r[(count + 8192) as usize] = {
                self.p_r[count as usize] = input_sample_r;
                self.p_r[count as usize]
            };
            let offset: f64 = depth + depth * f64::sin(self.sweep);
            count = i32::wrapping_add(count, f64::floor(offset) as i32);
            input_sample_l = self.p_l[count as usize] * (1.0 - (offset - f64::floor(offset)));
            input_sample_l += self.p_l[(count + 1) as usize];
            input_sample_l += self.p_l[(count + 2) as usize] * (offset - f64::floor(offset));
            input_sample_l -= (self.p_l[count as usize]
                - self.p_l[(count + 1) as usize]
                - (self.p_l[(count + 1) as usize] - self.p_l[(count + 2) as usize]))
                / 50.0;
            input_sample_l *= 0.5;
            input_sample_r = self.p_r[count as usize] * (1.0 - (offset - f64::floor(offset)));
            input_sample_r += self.p_r[(count + 1) as usize];
            input_sample_r += self.p_r[(count + 2) as usize] * (offset - f64::floor(offset));
            input_sample_r -= (self.p_r[count as usize]
                - self.p_r[(count + 1) as usize]
                - (self.p_r[(count + 1) as usize] - self.p_r[(count + 2) as usize]))
                / 50.0;
            input_sample_r *= 0.5;
            self.sweep += speed + speed_b * f64::sin(self.sweep_b) * depth_b;
            self.sweep_b += speed_b;
            if self.sweep > tupi {
                self.sweep -= tupi;
            }
            if self.sweep < 0.0 {
                self.sweep += tupi;
            }
            if self.sweep_b > tupi {
                self.sweep_b -= tupi;
            }
            self.gcount -= 1;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - f64::abs(wet));
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - f64::abs(wet));
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
