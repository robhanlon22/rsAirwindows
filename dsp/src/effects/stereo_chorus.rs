//! StereoChorus · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StereoChorus",
    "rsschs",
    &[Parameter::new("Speed", 0.0), Parameter::new("Depth", 0.0)],
);

#[derive(Debug)]
struct State {
    p_l: Box<[i32]>,
    p_r: Box<[i32]>,
    sweep_l: f64,
    sweep_r: f64,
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
    interpolation: crate::resample::Interpolator,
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
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0, 65536),
            p_r: crate::buffer(old.map(|s| &mut s.p_r), 0, 65536),
            sweep_l: 0.0,
            sweep_r: std::f64::consts::PI,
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
            interpolation: crate::resample::Interpolator::default(),
            noise: crate::noise::Stereo::default(),
        };
        state.sweep_l = std::f64::consts::PI / 2.7;
        state.flip = false;
        state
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
        let &[control_speed, control_depth] = params;
        let overallscale = crate::math::scale(sample_rate);
        self.interpolation.configure(overallscale);
        let speed = f64::powf(0.32 + f64::from(control_speed / 6.0f32), 10.0);
        let depth: f64 = f64::from(control_depth / 60.0f32) / speed;
        let tupi: f64 = std::f64::consts::PI * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.interpolation.advance() {
                self.air_factor_l = self.air_prev_l - input_sample_l;
                if self.flip {
                    self.air_even_l += self.air_factor_l;
                    self.air_odd_l -= self.air_factor_l;
                    self.air_factor_l = self.air_even_l;
                } else {
                    self.air_odd_l += self.air_factor_l;
                    self.air_even_l -= self.air_factor_l;
                    self.air_factor_l = self.air_odd_l;
                }
                self.air_odd_l =
                    (self.air_odd_l - (self.air_odd_l - self.air_even_l) / 256.0) / 1.0001;
                self.air_even_l =
                    (self.air_even_l - (self.air_even_l - self.air_odd_l) / 256.0) / 1.0001;
                self.air_prev_l = input_sample_l;
                input_sample_l += self.air_factor_l;
                self.air_factor_r = self.air_prev_r - input_sample_r;
                if self.flip {
                    self.air_even_r += self.air_factor_r;
                    self.air_odd_r -= self.air_factor_r;
                    self.air_factor_r = self.air_even_r;
                } else {
                    self.air_odd_r += self.air_factor_r;
                    self.air_even_r -= self.air_factor_r;
                    self.air_factor_r = self.air_odd_r;
                }
                self.air_odd_r =
                    (self.air_odd_r - (self.air_odd_r - self.air_even_r) / 256.0) / 1.0001;
                self.air_even_r =
                    (self.air_even_r - (self.air_even_r - self.air_odd_r) / 256.0) / 1.0001;
                self.air_prev_r = input_sample_r;
                input_sample_r += self.air_factor_r;
                self.flip = !self.flip;
                let mut temp_l: i32 = 0;
                let mut temp_r: i32 = 0;
                if self.gcount < 1 || self.gcount > 32760 {
                    self.gcount = 32760;
                }
                let mut count: i32 = self.gcount;
                self.p_l[(count + 32760) as usize] = {
                    self.p_l[count as usize] = (input_sample_l * 8388352.0) as i32;
                    self.p_l[count as usize]
                };
                let mut offset: f64 = depth + depth * f64::sin(self.sweep_l);
                count = i32::wrapping_add(count, f64::floor(offset) as i32);
                temp_l = i32::wrapping_add(
                    temp_l,
                    (f64::from(self.p_l[count as usize]) * (1.0 - (offset - f64::floor(offset))))
                        as i32,
                );
                temp_l = i32::wrapping_add(temp_l, self.p_l[(count + 1) as usize]);
                temp_l = i32::wrapping_add(
                    temp_l,
                    (f64::from(self.p_l[(count + 2) as usize]) * (offset - f64::floor(offset)))
                        as i32,
                );
                temp_l = i32::wrapping_sub(
                    temp_l,
                    (self.p_l[count as usize]
                        - self.p_l[(count + 1) as usize]
                        - (self.p_l[(count + 1) as usize] - self.p_l[(count + 2) as usize]))
                        / 50,
                );
                count = self.gcount;
                self.p_r[(count + 32760) as usize] = {
                    self.p_r[count as usize] = (input_sample_r * 8388352.0) as i32;
                    self.p_r[count as usize]
                };
                offset = depth + depth * f64::sin(self.sweep_r);
                count = i32::wrapping_add(count, f64::floor(offset) as i32);
                temp_r = i32::wrapping_add(
                    temp_r,
                    (f64::from(self.p_r[count as usize]) * (1.0 - (offset - f64::floor(offset))))
                        as i32,
                );
                temp_r = i32::wrapping_add(temp_r, self.p_r[(count + 1) as usize]);
                temp_r = i32::wrapping_add(
                    temp_r,
                    (f64::from(self.p_r[(count + 2) as usize]) * (offset - f64::floor(offset)))
                        as i32,
                );
                temp_r = i32::wrapping_sub(
                    temp_r,
                    (self.p_r[count as usize]
                        - self.p_r[(count + 1) as usize]
                        - (self.p_r[(count + 1) as usize] - self.p_r[(count + 2) as usize]))
                        / 50,
                );
                self.sweep_l += speed;
                self.sweep_r += speed;
                if self.sweep_l > tupi {
                    self.sweep_l -= tupi;
                }
                if self.sweep_r > tupi {
                    self.sweep_r -= tupi;
                }
                self.gcount -= 1;
                input_sample_l = f64::from(temp_l) / 16776704.0;
                input_sample_r = f64::from(temp_r) / 16776704.0;
                self.interpolation.push([input_sample_l, input_sample_r]);
            }
            [input_sample_l, input_sample_r] = self.interpolation.frame();
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
