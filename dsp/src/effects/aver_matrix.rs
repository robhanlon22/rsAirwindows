//! AverMatrix · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "AverMatrix",
    "rsavrm",
    &[
        Parameter::new("Average", 0.0)
            .linear(1.0, 10.0)
            .unit("taps"),
        Parameter::new("Depth", 0.0).linear(1.0, 10.0).unit("poles"),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    b_l: [[f64; 11]; 11],
    b_r: [[f64; 11]; 11],
    f: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            b_l: [[0.0; 11]; 11],
            b_r: [[0.0; 11]; 11],
            f: [0.0; 11],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_average, control_depth, control_inv_wet] = params;
        let mut overalltaps = f64::from(control_average) * 9.0 + 1.0;
        let mut taps: f64 = overalltaps;
        let overallpoles = f64::from(control_depth) * 9.0 + 1.0;
        let y_limit: i32 = (f64::floor(overallpoles) + 1.0) as i32;
        let y_partial: f64 = overallpoles - f64::floor(overallpoles);
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        let mut dry: f64 = 1.0 - wet;
        if dry > 1.0 {
            dry = 1.0;
        }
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
        if x_limit > 10 {
            x_limit = 10;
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
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut previous_pole_l: f64 = 0.0;
            let mut previous_pole_r: f64 = 0.0;
            {
                let mut y: i32 = 0;
                while y < y_limit {
                    {
                        let mut x: i32 = x_limit.min(9);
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
            input_sample_l = input_sample_l * wet + dry_sample_l * dry;
            input_sample_r = input_sample_r * wet + dry_sample_r * dry;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
