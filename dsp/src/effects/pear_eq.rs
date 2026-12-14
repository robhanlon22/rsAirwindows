//! PearEQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PearEQ",
    "rspeaq",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("HMid", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("Sub", 0.5),
    ],
);

const PEAR_MAX: i32 = 36;
const FIG_L: usize = 37;
const FIG_R: usize = 38;
const SLEW: usize = 41;
const FREQ: usize = 42;
const LEVL: usize = 43;
#[derive(Debug)]
struct State {
    pear_a: [f64; 44],
    pear_b: [f64; 44],
    pear_c: [f64; 44],
    pear_d: [f64; 44],
    pear_e: [f64; 44],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pear_a: [0.0; 44],
            pear_b: [0.0; 44],
            pear_c: [0.0; 44],
            pear_d: [0.0; 44],
            pear_e: [0.0; 44],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_h_mid, control_mid, control_l_mid, control_bass, control_sub] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let top_levl = f64::sqrt(f64::from(control_high) + 0.5);
        self.pear_a[LEVL] = f64::sqrt(f64::from(control_h_mid) + 0.5);
        self.pear_b[LEVL] = f64::sqrt(f64::from(control_mid) + 0.5);
        self.pear_c[LEVL] = f64::sqrt(f64::from(control_l_mid) + 0.5);
        self.pear_d[LEVL] = f64::sqrt(f64::from(control_bass) + 0.5);
        self.pear_e[LEVL] = f64::sqrt(f64::from(control_sub) + 0.5);
        let freq_factor = f64::sqrt(overallscale) + overallscale * 0.5;
        self.pear_a[FREQ] = f64::powf(0.564, freq_factor + 0.85);
        self.pear_b[FREQ] = f64::powf(0.564, freq_factor + 1.9);
        self.pear_c[FREQ] = f64::powf(0.564, freq_factor + 4.1);
        self.pear_d[FREQ] = f64::powf(0.564, freq_factor + 6.2);
        self.pear_e[FREQ] = f64::powf(0.564, freq_factor + 7.7);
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
                    self.pear_d[FIG_L] = self.pear_c[FIG_L];
                    self.pear_d[FIG_R] = self.pear_c[FIG_R];
                    self.pear_d[SLEW] = (self.pear_d[FIG_L] - self.pear_d[x as usize]
                        + self.pear_d[(x + 1) as usize])
                        * self.pear_d[FREQ]
                        * 0.5;
                    self.pear_d[x as usize] = {
                        self.pear_d[FIG_L] = self.pear_d[FREQ] * self.pear_c[FIG_L]
                            + (1.0 - self.pear_d[FREQ])
                                * (self.pear_d[x as usize] + self.pear_d[(x + 1) as usize]);
                        self.pear_d[FIG_L]
                    };
                    self.pear_d[(x + 1) as usize] = self.pear_d[SLEW];
                    self.pear_d[SLEW] = (self.pear_d[FIG_R] - self.pear_d[(x + 2) as usize]
                        + self.pear_d[(x + 3) as usize])
                        * self.pear_d[FREQ]
                        * 0.5;
                    self.pear_d[(x + 2) as usize] = {
                        self.pear_d[FIG_R] = self.pear_d[FREQ] * self.pear_c[FIG_R]
                            + (1.0 - self.pear_d[FREQ])
                                * (self.pear_d[(x + 2) as usize] + self.pear_d[(x + 3) as usize]);
                        self.pear_d[FIG_R]
                    };
                    self.pear_d[(x + 3) as usize] = self.pear_d[SLEW];
                    self.pear_c[FIG_L] -= self.pear_d[FIG_L];
                    self.pear_c[FIG_R] -= self.pear_d[FIG_R];
                    self.pear_e[FIG_L] = self.pear_d[FIG_L];
                    self.pear_e[FIG_R] = self.pear_d[FIG_R];
                    self.pear_e[SLEW] = (self.pear_e[FIG_L] - self.pear_e[x as usize]
                        + self.pear_e[(x + 1) as usize])
                        * self.pear_e[FREQ]
                        * 0.5;
                    self.pear_e[x as usize] = {
                        self.pear_e[FIG_L] = self.pear_e[FREQ] * self.pear_d[FIG_L]
                            + (1.0 - self.pear_e[FREQ])
                                * (self.pear_e[x as usize] + self.pear_e[(x + 1) as usize]);
                        self.pear_e[FIG_L]
                    };
                    self.pear_e[(x + 1) as usize] = self.pear_e[SLEW];
                    self.pear_e[SLEW] = (self.pear_e[FIG_R] - self.pear_e[(x + 2) as usize]
                        + self.pear_e[(x + 3) as usize])
                        * self.pear_e[FREQ]
                        * 0.5;
                    self.pear_e[(x + 2) as usize] = {
                        self.pear_e[FIG_R] = self.pear_e[FREQ] * self.pear_d[FIG_R]
                            + (1.0 - self.pear_e[FREQ])
                                * (self.pear_e[(x + 2) as usize] + self.pear_e[(x + 3) as usize]);
                        self.pear_e[FIG_R]
                    };
                    self.pear_e[(x + 3) as usize] = self.pear_e[SLEW];
                    self.pear_d[FIG_L] -= self.pear_e[FIG_L];
                    self.pear_d[FIG_R] -= self.pear_e[FIG_R];
                    input_sample_l *= top_levl;
                    input_sample_r *= top_levl;
                    input_sample_l += self.pear_a[FIG_L] * self.pear_a[LEVL];
                    input_sample_r += self.pear_a[FIG_R] * self.pear_a[LEVL];
                    input_sample_l += self.pear_b[FIG_L] * self.pear_b[LEVL];
                    input_sample_r += self.pear_b[FIG_R] * self.pear_b[LEVL];
                    input_sample_l += self.pear_c[FIG_L] * self.pear_c[LEVL];
                    input_sample_r += self.pear_c[FIG_R] * self.pear_c[LEVL];
                    input_sample_l += self.pear_d[FIG_L] * self.pear_d[LEVL];
                    input_sample_r += self.pear_d[FIG_R] * self.pear_d[LEVL];
                    input_sample_l += self.pear_e[FIG_L] * self.pear_e[LEVL];
                    input_sample_r += self.pear_e[FIG_R] * self.pear_e[LEVL];
                    x = i32::wrapping_add(x, 4);
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
