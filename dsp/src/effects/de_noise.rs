//! DeNoise · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeNoise",
    "rsdnoi",
    &[
        Parameter::new("High", 0.0),
        Parameter::new("HMid", 0.0),
        Parameter::new("Mid", 0.0),
        Parameter::new("LMid", 0.0),
        Parameter::new("Bass", 0.0),
        Parameter::new("Sub", 0.0),
        Parameter::new("Speed", 0.25),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const PEAR_MAX: i32 = 36;
const FIG_L: usize = 37;
const FIG_R: usize = 39;
const SLEW: usize = 41;
const FREQ: usize = 42;
const LEVL_L: usize = 43;
const LEVL_R: usize = 44;
#[derive(Debug)]
struct State {
    top_levl_l: f64,
    top_levl_r: f64,
    pear_a: [f64; 45],
    pear_b: [f64; 45],
    pear_c: [f64; 45],
    pear_d: [f64; 45],
    pear_e: [f64; 45],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            top_levl_l: 1.0,
            top_levl_r: 1.0,
            pear_a: [0.0; 45],
            pear_b: [0.0; 45],
            pear_c: [0.0; 45],
            pear_d: [0.0; 45],
            pear_e: [0.0; 45],
            noise: crate::noise::Stereo::default(),
        };
        state.pear_a[LEVL_L] = 1.0;
        state.pear_b[LEVL_L] = 1.0;
        state.pear_c[LEVL_L] = 1.0;
        state.pear_d[LEVL_L] = 1.0;
        state.pear_e[LEVL_L] = 1.0;
        state.pear_a[LEVL_R] = 1.0;
        state.pear_b[LEVL_R] = 1.0;
        state.pear_c[LEVL_R] = 1.0;
        state.pear_d[LEVL_R] = 1.0;
        state.pear_e[LEVL_R] = 1.0;
        state
    }
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_h_mid, control_mid, control_l_mid, control_bass, control_sub, control_speed, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let top_thresh = f64::powf(f64::from(control_high) * 0.25, 4.0);
        let pear_a_thresh = f64::powf(f64::from(control_h_mid) * 0.25, 4.0);
        let pear_b_thresh = f64::powf(f64::from(control_mid) * 0.25, 4.0);
        let pear_c_thresh = f64::powf(f64::from(control_l_mid) * 0.25, 4.0);
        let pear_d_thresh = f64::powf(f64::from(control_bass) * 0.25, 4.0);
        let pear_e_thresh = f64::powf(f64::from(control_sub) * 0.25, 4.0);
        let spd = f64::powf(f64::from(control_speed), 3.0) / overallscale;
        let wet = f64::from(control_dry_wet);
        let freq_factor = f64::sqrt(overallscale) + overallscale * 0.5;
        self.pear_a[FREQ] = f64::powf(0.564, freq_factor + 0.85);
        self.pear_b[FREQ] = f64::powf(0.564, freq_factor + 1.9);
        self.pear_c[FREQ] = f64::powf(0.564, freq_factor + 4.1);
        self.pear_d[FREQ] = f64::powf(0.564, freq_factor + 6.2);
        self.pear_e[FREQ] = f64::powf(0.564, freq_factor + 7.7);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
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
                    self.top_levl_l *= 1.0 - spd;
                    self.top_levl_l += if f64::abs(input_sample_l) < top_thresh {
                        0.0
                    } else {
                        spd * 2.0
                    };
                    input_sample_l *= f64::min(self.top_levl_l, 1.0);
                    self.pear_a[LEVL_L] *= 1.0 - spd * self.pear_a[FREQ];
                    self.pear_a[LEVL_L] += if f64::abs(self.pear_a[FIG_L]) < pear_a_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_a[FREQ]
                    };
                    input_sample_l += self.pear_a[FIG_L] * f64::min(self.pear_a[LEVL_L], 1.0);
                    self.pear_b[LEVL_L] *= 1.0 - spd * self.pear_b[FREQ];
                    self.pear_b[LEVL_L] += if f64::abs(self.pear_b[FIG_L]) < pear_b_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_b[FREQ]
                    };
                    input_sample_l += self.pear_b[FIG_L] * f64::min(self.pear_b[LEVL_L], 1.0);
                    self.pear_c[LEVL_L] *= 1.0 - spd * self.pear_c[FREQ];
                    self.pear_c[LEVL_L] += if f64::abs(self.pear_c[FIG_L]) < pear_c_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_c[FREQ]
                    };
                    input_sample_l += self.pear_c[FIG_L] * f64::min(self.pear_c[LEVL_L], 1.0);
                    self.pear_d[LEVL_L] *= 1.0 - spd * self.pear_d[FREQ];
                    self.pear_d[LEVL_L] += if f64::abs(self.pear_d[FIG_L]) < pear_d_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_d[FREQ]
                    };
                    input_sample_l += self.pear_d[FIG_L] * f64::min(self.pear_d[LEVL_L], 1.0);
                    self.pear_e[LEVL_L] *= 1.0 - spd * self.pear_e[FREQ];
                    self.pear_e[LEVL_L] += if f64::abs(self.pear_e[FIG_L]) < pear_e_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_e[FREQ]
                    };
                    input_sample_l += self.pear_e[FIG_L] * f64::min(self.pear_e[LEVL_L], 1.0);
                    self.top_levl_r *= 1.0 - spd;
                    self.top_levl_r += if f64::abs(input_sample_r) < top_thresh {
                        0.0
                    } else {
                        spd * 2.0
                    };
                    input_sample_r *= f64::min(self.top_levl_r, 1.0);
                    self.pear_a[LEVL_R] *= 1.0 - spd * self.pear_a[FREQ];
                    self.pear_a[LEVL_R] += if f64::abs(self.pear_a[FIG_R]) < pear_a_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_a[FREQ]
                    };
                    input_sample_r += self.pear_a[FIG_R] * f64::min(self.pear_a[LEVL_R], 1.0);
                    self.pear_b[LEVL_R] *= 1.0 - spd * self.pear_b[FREQ];
                    self.pear_b[LEVL_R] += if f64::abs(self.pear_b[FIG_R]) < pear_b_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_b[FREQ]
                    };
                    input_sample_r += self.pear_b[FIG_R] * f64::min(self.pear_b[LEVL_R], 1.0);
                    self.pear_c[LEVL_R] *= 1.0 - spd * self.pear_c[FREQ];
                    self.pear_c[LEVL_R] += if f64::abs(self.pear_c[FIG_R]) < pear_c_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_c[FREQ]
                    };
                    input_sample_r += self.pear_c[FIG_R] * f64::min(self.pear_c[LEVL_R], 1.0);
                    self.pear_d[LEVL_R] *= 1.0 - spd * self.pear_d[FREQ];
                    self.pear_d[LEVL_R] += if f64::abs(self.pear_d[FIG_R]) < pear_d_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_d[FREQ]
                    };
                    input_sample_r += self.pear_d[FIG_R] * f64::min(self.pear_d[LEVL_R], 1.0);
                    self.pear_e[LEVL_R] *= 1.0 - spd * self.pear_e[FREQ];
                    self.pear_e[LEVL_R] += if f64::abs(self.pear_e[FIG_R]) < pear_e_thresh {
                        0.0
                    } else {
                        spd * 2.0 * self.pear_e[FREQ]
                    };
                    input_sample_r += self.pear_e[FIG_R] * f64::min(self.pear_e[LEVL_R], 1.0);
                    x = i32::wrapping_add(x, 4);
                }
            }
            if wet == 0.0 {
                dry_sample_l = input_sample_l - dry_sample_l;
                dry_sample_r = input_sample_r - dry_sample_r;
            }
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
