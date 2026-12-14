//! DarkNoise · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DarkNoise",
    "rsdkns",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Dark", 1.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    r_l: Box<[f64]>,
    b_l: [[f64; 11]; 11],
    last_randy_l: f64,
    output_noise_l: f64,
    r_r: Box<[f64]>,
    b_r: [[f64; 11]; 11],
    last_randy_r: f64,
    output_noise_r: f64,
    freq: i32,
    f: [f64; 11],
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
            r_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_l), 0.0, 8193),
            b_l: [[0.0; 11]; 11],
            last_randy_l: 0.0,
            output_noise_l: 0.5,
            r_r: crate::buffer(old.map(|s| &mut s.r_r), 0.0, 8193),
            b_r: [[0.0; 11]; 11],
            last_randy_r: 0.0,
            output_noise_r: 0.5,
            freq: 1,
            f: [0.0; 11],
            noise: crate::noise::Stereo::default(),
        };
        for count in 0i32..8192 {
            state.r_l[count as usize] = 0.5;
            state.r_r[count as usize] = 0.5;
        }
        state
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freq, control_dark, control_output, control_dry_wet] = params;
        let mut freq_target: i32 = (f64::powf(f64::from(control_freq), 3.0) * 8192.0) as i32;
        if freq_target < 2 {
            freq_target = 2;
        }
        let volume_scale: f64 = 1.0 / f64::from(freq_target) * f64::sqrt(f64::from(freq_target));
        let mut overalltaps = f64::powf(f64::from(control_freq), 2.0) * 8.0 + 2.0;
        let mut taps: f64 = overalltaps;
        let overallpoles = f64::from(control_freq) * 9.0 + 1.0;
        let y_limit: i32 = (f64::floor(overallpoles) + 1.0) as i32;
        let y_partial: f64 = overallpoles - f64::floor(overallpoles);
        let mut x_limit: i32 = 1;
        {
            let mut x: i32 = 0;
            while x < 11 {
                if taps > 1.0 {
                    self.f[x as usize] = 1.0;
                    taps -= 1.0;
                    x_limit += 1;
                } else {
                    self.f[x as usize] = taps;
                    taps = 0.0;
                }
                x += 1;
            }
        }
        if x_limit > 9 {
            x_limit = 9;
        }
        if overalltaps < 1.0 {
            overalltaps = 1.0;
        }
        {
            let mut x: i32 = 0;
            while x < x_limit {
                self.f[x as usize] /= overalltaps;
                x += 1;
            }
        }
        let dark = f64::from(control_dark);
        let out = f64::from(control_output) * 0.5;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if freq_target < self.freq {
                self.output_noise_l =
                    (self.output_noise_l - 0.5) * (1.0 - 1.0 / f64::from(self.freq)) + 0.5;
                self.output_noise_r =
                    (self.output_noise_r - 0.5) * (1.0 - 1.0 / f64::from(self.freq)) + 0.5;
                self.r_l[self.freq as usize] = 0.5;
                self.r_r[self.freq as usize] = 0.5;
                self.freq -= 1;
            }
            if freq_target > self.freq {
                self.freq += 1;
            }
            let randy_l: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            let randy_r: f64 = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            let replacement_bin_l: i32 = (randy_l * f64::from(self.freq)) as i32;
            self.output_noise_l -= self.r_l[replacement_bin_l as usize];
            self.r_l[replacement_bin_l as usize] = self.last_randy_l;
            self.output_noise_l += self.last_randy_l;
            self.last_randy_l = randy_l;
            let replacement_bin_r: i32 = (randy_r * f64::from(self.freq)) as i32;
            self.output_noise_r -= self.r_r[replacement_bin_r as usize];
            self.r_r[replacement_bin_r as usize] = self.last_randy_r;
            self.output_noise_r += self.last_randy_r;
            self.last_randy_r = randy_r;
            input_sample_l = (-0.5 + self.output_noise_l) * volume_scale;
            input_sample_r = (-0.5 + self.output_noise_r) * volume_scale;
            let nondark_sample_l: f64 = input_sample_l;
            let nondark_sample_r: f64 = input_sample_r;
            let mut previous_pole_l: f64 = 0.0;
            let mut previous_pole_r: f64 = 0.0;
            {
                let mut y: i32 = 0;
                while y < y_limit {
                    {
                        let mut x: i32 = x_limit;
                        while x >= 0 {
                            self.b_l[(x + 1) as usize][y as usize] =
                                self.b_l[x as usize][y as usize];
                            self.b_r[(x + 1) as usize][y as usize] =
                                self.b_r[x as usize][y as usize];
                            x -= 1;
                        }
                    }
                    self.b_l[0][y as usize] = {
                        previous_pole_l = input_sample_l;
                        previous_pole_l
                    };
                    self.b_r[0][y as usize] = {
                        previous_pole_r = input_sample_r;
                        previous_pole_r
                    };
                    input_sample_l = 0.0;
                    input_sample_r = 0.0;
                    {
                        let mut x: i32 = 0;
                        while x < x_limit {
                            input_sample_l += self.b_l[x as usize][y as usize] * self.f[x as usize];
                            input_sample_r += self.b_r[x as usize][y as usize] * self.f[x as usize];
                            x += 1;
                        }
                    }
                    y += 1;
                }
            }
            input_sample_l = previous_pole_l * (1.0 - y_partial) + input_sample_l * y_partial;
            input_sample_r = previous_pole_r * (1.0 - y_partial) + input_sample_r * y_partial;
            if dark != 1.0 {
                input_sample_l = input_sample_l * dark + nondark_sample_l * (1.0 - dark);
                input_sample_r = input_sample_r * dark + nondark_sample_r * (1.0 - dark);
            }
            if out != 1.0 {
                input_sample_l *= out;
                input_sample_r *= out;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
