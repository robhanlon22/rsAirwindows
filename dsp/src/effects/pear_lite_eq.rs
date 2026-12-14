//! PearLiteEQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PearLiteEQ",
    "rspeap",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

const PEAR_MAX: i32 = 32;
const FIG_L: usize = 33;
const FIG_R: usize = 34;
const SLEW: usize = 37;
const FREQ: usize = 38;
const LEVL: usize = 39;
#[derive(Debug)]
struct State {
    pear_a: [f64; 40],
    pear_b: [f64; 40],
    pear_c: [f64; 40],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pear_a: [0.0; 40],
            pear_b: [0.0; 40],
            pear_c: [0.0; 40],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_h_mid, control_l_mid, control_bass] = params;
        let overallscale = crate::math::scale(sample_rate);
        let top_levl = f64::sqrt(f64::from(control_high) + 0.5);
        self.pear_a[LEVL] = f64::sqrt(f64::from(control_h_mid) + 0.5);
        self.pear_b[LEVL] = f64::sqrt(f64::from(control_l_mid) + 0.5);
        self.pear_c[LEVL] = f64::sqrt(f64::from(control_bass) + 0.5);
        let freq_factor = f64::sqrt(overallscale) + overallscale * 0.5;
        self.pear_a[FREQ] = f64::powf(0.564, freq_factor + 0.85);
        self.pear_b[FREQ] = f64::powf(0.564, freq_factor + 4.1);
        self.pear_c[FREQ] = f64::powf(0.564, freq_factor + 7.1);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut x: i32 = 0;
                while x < PEAR_MAX {
                    self.pear_a[FIG_L] = input_sample_l;
                    self.pear_a[FIG_R] = input_sample_r;
                    self.pear_a[SLEW] = (self.pear_a[FIG_L] - self.pear_a[x as usize]
                        + self.pear_a[(x + 1) as usize])
                        * self.pear_a[FREQ]
                        * 0.5;
                    self.pear_a[x as usize] = {
                        self.pear_a[FIG_L] = self.pear_a[FREQ] * self.pear_a[FIG_L]
                            + (1.0 - self.pear_a[FREQ])
                                * (self.pear_a[x as usize] + self.pear_a[(x + 1) as usize]);
                        self.pear_a[FIG_L]
                    };
                    self.pear_a[(x + 1) as usize] = self.pear_a[SLEW];
                    self.pear_a[SLEW] = (self.pear_a[FIG_R] - self.pear_a[(x + 2) as usize]
                        + self.pear_a[(x + 3) as usize])
                        * self.pear_a[FREQ]
                        * 0.5;
                    self.pear_a[(x + 2) as usize] = {
                        self.pear_a[FIG_R] = self.pear_a[FREQ] * self.pear_a[FIG_R]
                            + (1.0 - self.pear_a[FREQ])
                                * (self.pear_a[(x + 2) as usize] + self.pear_a[(x + 3) as usize]);
                        self.pear_a[FIG_R]
                    };
                    self.pear_a[(x + 3) as usize] = self.pear_a[SLEW];
                    input_sample_l -= self.pear_a[FIG_L];
                    input_sample_r -= self.pear_a[FIG_R];
                    self.pear_b[FIG_L] = self.pear_a[FIG_L];
                    self.pear_b[FIG_R] = self.pear_a[FIG_R];
                    self.pear_b[SLEW] = (self.pear_b[FIG_L] - self.pear_b[x as usize]
                        + self.pear_b[(x + 1) as usize])
                        * self.pear_b[FREQ]
                        * 0.5;
                    self.pear_b[x as usize] = {
                        self.pear_b[FIG_L] = self.pear_b[FREQ] * self.pear_a[FIG_L]
                            + (1.0 - self.pear_b[FREQ])
                                * (self.pear_b[x as usize] + self.pear_b[(x + 1) as usize]);
                        self.pear_b[FIG_L]
                    };
                    self.pear_b[(x + 1) as usize] = self.pear_b[SLEW];
                    self.pear_b[SLEW] = (self.pear_b[FIG_R] - self.pear_b[(x + 2) as usize]
                        + self.pear_b[(x + 3) as usize])
                        * self.pear_b[FREQ]
                        * 0.5;
                    self.pear_b[(x + 2) as usize] = {
                        self.pear_b[FIG_R] = self.pear_b[FREQ] * self.pear_a[FIG_R]
                            + (1.0 - self.pear_b[FREQ])
                                * (self.pear_b[(x + 2) as usize] + self.pear_b[(x + 3) as usize]);
                        self.pear_b[FIG_R]
                    };
                    self.pear_b[(x + 3) as usize] = self.pear_b[SLEW];
                    self.pear_a[FIG_L] -= self.pear_b[FIG_L];
                    self.pear_a[FIG_R] -= self.pear_b[FIG_R];
                    self.pear_c[FIG_L] = self.pear_b[FIG_L];
                    self.pear_c[FIG_R] = self.pear_b[FIG_R];
                    self.pear_c[SLEW] = (self.pear_c[FIG_L] - self.pear_c[x as usize]
                        + self.pear_c[(x + 1) as usize])
                        * self.pear_c[FREQ]
                        * 0.5;
                    self.pear_c[x as usize] = {
                        self.pear_c[FIG_L] = self.pear_c[FREQ] * self.pear_b[FIG_L]
                            + (1.0 - self.pear_c[FREQ])
                                * (self.pear_c[x as usize] + self.pear_c[(x + 1) as usize]);
                        self.pear_c[FIG_L]
                    };
                    self.pear_c[(x + 1) as usize] = self.pear_c[SLEW];
                    self.pear_c[SLEW] = (self.pear_c[FIG_R] - self.pear_c[(x + 2) as usize]
                        + self.pear_c[(x + 3) as usize])
                        * self.pear_c[FREQ]
                        * 0.5;
                    self.pear_c[(x + 2) as usize] = {
                        self.pear_c[FIG_R] = self.pear_c[FREQ] * self.pear_b[FIG_R]
                            + (1.0 - self.pear_c[FREQ])
                                * (self.pear_c[(x + 2) as usize] + self.pear_c[(x + 3) as usize]);
                        self.pear_c[FIG_R]
                    };
                    self.pear_c[(x + 3) as usize] = self.pear_c[SLEW];
                    self.pear_b[FIG_L] -= self.pear_c[FIG_L];
                    self.pear_b[FIG_R] -= self.pear_c[FIG_R];
                    input_sample_l *= top_levl;
                    input_sample_r *= top_levl;
                    input_sample_l += self.pear_a[FIG_L] * self.pear_a[LEVL];
                    input_sample_r += self.pear_a[FIG_R] * self.pear_a[LEVL];
                    input_sample_l += self.pear_b[FIG_L] * self.pear_b[LEVL];
                    input_sample_r += self.pear_b[FIG_R] * self.pear_b[LEVL];
                    input_sample_l += self.pear_c[FIG_L] * self.pear_c[LEVL];
                    input_sample_r += self.pear_c[FIG_R] * self.pear_c[LEVL];
                    x = i32::wrapping_add(x, 4);
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
