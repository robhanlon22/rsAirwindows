//! FatEQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "FatEQ",
    "rsfatq",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("Out", 1.0),
    ],
)
.with_latency(1);

const PEAR_MAX: i32 = 24;
const FIG_L: usize = 25;
const FIG_R: usize = 26;
const SLEW: usize = 29;
const FREQ: usize = 30;
const LEVL: usize = 31;
#[derive(Debug, Default)]
struct State {
    pear_a: [f64; 32],
    pear_b: [f64; 32],
    pear_c: [f64; 32],
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    noise: crate::noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high, control_h_mid, control_l_mid, control_bass, control_out] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let mut top_levl = f64::from(control_high) * 2.0;
        if top_levl < 1.0 {
            top_levl = f64::sqrt(top_levl);
        }
        self.pear_a[LEVL] = f64::from(control_h_mid) * 2.0;
        if self.pear_a[LEVL] < 1.0 {
            self.pear_a[LEVL] = f64::sqrt(self.pear_a[LEVL]);
        }
        self.pear_b[LEVL] = f64::from(control_l_mid) * 2.0;
        if self.pear_b[LEVL] < 1.0 {
            self.pear_b[LEVL] = f64::sqrt(self.pear_b[LEVL]);
        }
        self.pear_c[LEVL] = f64::from(control_bass) * 2.0;
        if self.pear_c[LEVL] < 1.0 {
            self.pear_c[LEVL] = f64::sqrt(self.pear_c[LEVL]);
        }
        let out = f64::from(control_out);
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
                    let mut altered: f64 = input_sample_l;
                    if top_levl > 1.0 {
                        altered = (input_sample_l * std::f64::consts::FRAC_PI_2)
                            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                        let x_: f64 = altered * altered;
                        let mut temp: f64 = altered * x_;
                        altered -= temp / 6.0;
                        temp *= x_;
                        altered += temp / 120.0;
                        temp *= x_;
                        altered -= temp / 5040.0;
                        temp *= x_;
                        altered += temp / 362880.0;
                        temp *= x_;
                        altered -= temp / 39916800.0;
                    }
                    if top_levl < 1.0 {
                        altered = input_sample_l.clamp(-1.0, 1.0);
                        let polarity: f64 = altered;
                        let x_: f64 = input_sample_l * altered;
                        let mut temp: f64 = x_;
                        altered = temp / 2.0;
                        temp *= x_;
                        altered -= temp / 24.0;
                        temp *= x_;
                        altered += temp / 720.0;
                        temp *= x_;
                        altered -= temp / 40320.0;
                        temp *= x_;
                        altered += temp / 3628800.0;
                        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
                    }
                    input_sample_l = input_sample_l * (1.0 - f64::abs(top_levl - 1.0))
                        + altered * f64::abs(top_levl - 1.0);
                    altered = self.pear_a[FIG_L];
                    if self.pear_a[LEVL] > 1.0 {
                        altered = (self.pear_a[FIG_L] * std::f64::consts::FRAC_PI_2)
                            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                        let x_: f64 = altered * altered;
                        let mut temp: f64 = altered * x_;
                        altered -= temp / 6.0;
                        temp *= x_;
                        altered += temp / 120.0;
                        temp *= x_;
                        altered -= temp / 5040.0;
                        temp *= x_;
                        altered += temp / 362880.0;
                        temp *= x_;
                        altered -= temp / 39916800.0;
                    }
                    if self.pear_a[LEVL] < 1.0 {
                        altered = self.pear_a[FIG_L].clamp(-1.0, 1.0);
                        let polarity: f64 = altered;
                        let x_: f64 = self.pear_a[FIG_L] * altered;
                        let mut temp: f64 = x_;
                        altered = temp / 2.0;
                        temp *= x_;
                        altered -= temp / 24.0;
                        temp *= x_;
                        altered += temp / 720.0;
                        temp *= x_;
                        altered -= temp / 40320.0;
                        temp *= x_;
                        altered += temp / 3628800.0;
                        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
                    }
                    input_sample_l += self.pear_a[FIG_L]
                        * (1.0 - f64::abs(self.pear_a[LEVL] - 1.0))
                        + altered * f64::abs(self.pear_a[LEVL] - 1.0);
                    altered = self.pear_b[FIG_L];
                    if self.pear_b[LEVL] > 1.0 {
                        altered = (self.pear_b[FIG_L] * std::f64::consts::FRAC_PI_2)
                            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                        let x_: f64 = altered * altered;
                        let mut temp: f64 = altered * x_;
                        altered -= temp / 6.0;
                        temp *= x_;
                        altered += temp / 120.0;
                        temp *= x_;
                        altered -= temp / 5040.0;
                        temp *= x_;
                        altered += temp / 362880.0;
                        temp *= x_;
                        altered -= temp / 39916800.0;
                    }
                    if self.pear_b[LEVL] < 1.0 {
                        altered = self.pear_b[FIG_L].clamp(-1.0, 1.0);
                        let polarity: f64 = altered;
                        let x_: f64 = self.pear_b[FIG_L] * altered;
                        let mut temp: f64 = x_;
                        altered = temp / 2.0;
                        temp *= x_;
                        altered -= temp / 24.0;
                        temp *= x_;
                        altered += temp / 720.0;
                        temp *= x_;
                        altered -= temp / 40320.0;
                        temp *= x_;
                        altered += temp / 3628800.0;
                        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
                    }
                    input_sample_l += self.pear_b[FIG_L]
                        * (1.0 - f64::abs(self.pear_b[LEVL] - 1.0))
                        + altered * f64::abs(self.pear_b[LEVL] - 1.0);
                    altered = self.pear_c[FIG_L];
                    if self.pear_c[LEVL] > 1.0 {
                        altered = (self.pear_c[FIG_L] * std::f64::consts::FRAC_PI_2)
                            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                        let x_: f64 = altered * altered;
                        let mut temp: f64 = altered * x_;
                        altered -= temp / 6.0;
                        temp *= x_;
                        altered += temp / 120.0;
                        temp *= x_;
                        altered -= temp / 5040.0;
                        temp *= x_;
                        altered += temp / 362880.0;
                        temp *= x_;
                        altered -= temp / 39916800.0;
                    }
                    if self.pear_c[LEVL] < 1.0 {
                        altered = self.pear_c[FIG_L].clamp(-1.0, 1.0);
                        let polarity: f64 = altered;
                        let x_: f64 = self.pear_c[FIG_L] * altered;
                        let mut temp: f64 = x_;
                        altered = temp / 2.0;
                        temp *= x_;
                        altered -= temp / 24.0;
                        temp *= x_;
                        altered += temp / 720.0;
                        temp *= x_;
                        altered -= temp / 40320.0;
                        temp *= x_;
                        altered += temp / 3628800.0;
                        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
                    }
                    input_sample_l += self.pear_c[FIG_L]
                        * (1.0 - f64::abs(self.pear_c[LEVL] - 1.0))
                        + altered * f64::abs(self.pear_c[LEVL] - 1.0);
                    altered = input_sample_r;
                    if top_levl > 1.0 {
                        altered = (input_sample_r * std::f64::consts::FRAC_PI_2)
                            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                        let x_: f64 = altered * altered;
                        let mut temp: f64 = altered * x_;
                        altered -= temp / 6.0;
                        temp *= x_;
                        altered += temp / 120.0;
                        temp *= x_;
                        altered -= temp / 5040.0;
                        temp *= x_;
                        altered += temp / 362880.0;
                        temp *= x_;
                        altered -= temp / 39916800.0;
                    }
                    if top_levl < 1.0 {
                        altered = input_sample_r.clamp(-1.0, 1.0);
                        let polarity: f64 = altered;
                        let x_: f64 = input_sample_r * altered;
                        let mut temp: f64 = x_;
                        altered = temp / 2.0;
                        temp *= x_;
                        altered -= temp / 24.0;
                        temp *= x_;
                        altered += temp / 720.0;
                        temp *= x_;
                        altered -= temp / 40320.0;
                        temp *= x_;
                        altered += temp / 3628800.0;
                        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
                    }
                    input_sample_r = input_sample_r * (1.0 - f64::abs(top_levl - 1.0))
                        + altered * f64::abs(top_levl - 1.0);
                    altered = self.pear_a[FIG_R];
                    if self.pear_a[LEVL] > 1.0 {
                        altered = (self.pear_a[FIG_R] * std::f64::consts::FRAC_PI_2)
                            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                        let x_: f64 = altered * altered;
                        let mut temp: f64 = altered * x_;
                        altered -= temp / 6.0;
                        temp *= x_;
                        altered += temp / 120.0;
                        temp *= x_;
                        altered -= temp / 5040.0;
                        temp *= x_;
                        altered += temp / 362880.0;
                        temp *= x_;
                        altered -= temp / 39916800.0;
                    }
                    if self.pear_a[LEVL] < 1.0 {
                        altered = self.pear_a[FIG_R].clamp(-1.0, 1.0);
                        let polarity: f64 = altered;
                        let x_: f64 = self.pear_a[FIG_R] * altered;
                        let mut temp: f64 = x_;
                        altered = temp / 2.0;
                        temp *= x_;
                        altered -= temp / 24.0;
                        temp *= x_;
                        altered += temp / 720.0;
                        temp *= x_;
                        altered -= temp / 40320.0;
                        temp *= x_;
                        altered += temp / 3628800.0;
                        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
                    }
                    input_sample_r += self.pear_a[FIG_R]
                        * (1.0 - f64::abs(self.pear_a[LEVL] - 1.0))
                        + altered * f64::abs(self.pear_a[LEVL] - 1.0);
                    altered = self.pear_b[FIG_R];
                    if self.pear_b[LEVL] > 1.0 {
                        altered = (self.pear_b[FIG_R] * std::f64::consts::FRAC_PI_2)
                            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                        let x_: f64 = altered * altered;
                        let mut temp: f64 = altered * x_;
                        altered -= temp / 6.0;
                        temp *= x_;
                        altered += temp / 120.0;
                        temp *= x_;
                        altered -= temp / 5040.0;
                        temp *= x_;
                        altered += temp / 362880.0;
                        temp *= x_;
                        altered -= temp / 39916800.0;
                    }
                    if self.pear_b[LEVL] < 1.0 {
                        altered = self.pear_b[FIG_R].clamp(-1.0, 1.0);
                        let polarity: f64 = altered;
                        let x_: f64 = self.pear_b[FIG_R] * altered;
                        let mut temp: f64 = x_;
                        altered = temp / 2.0;
                        temp *= x_;
                        altered -= temp / 24.0;
                        temp *= x_;
                        altered += temp / 720.0;
                        temp *= x_;
                        altered -= temp / 40320.0;
                        temp *= x_;
                        altered += temp / 3628800.0;
                        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
                    }
                    input_sample_r += self.pear_b[FIG_R]
                        * (1.0 - f64::abs(self.pear_b[LEVL] - 1.0))
                        + altered * f64::abs(self.pear_b[LEVL] - 1.0);
                    altered = self.pear_c[FIG_R];
                    if self.pear_c[LEVL] > 1.0 {
                        altered = (self.pear_c[FIG_R] * std::f64::consts::FRAC_PI_2)
                            .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
                        let x_: f64 = altered * altered;
                        let mut temp: f64 = altered * x_;
                        altered -= temp / 6.0;
                        temp *= x_;
                        altered += temp / 120.0;
                        temp *= x_;
                        altered -= temp / 5040.0;
                        temp *= x_;
                        altered += temp / 362880.0;
                        temp *= x_;
                        altered -= temp / 39916800.0;
                    }
                    if self.pear_c[LEVL] < 1.0 {
                        altered = self.pear_c[FIG_R].clamp(-1.0, 1.0);
                        let polarity: f64 = altered;
                        let x_: f64 = self.pear_c[FIG_R] * altered;
                        let mut temp: f64 = x_;
                        altered = temp / 2.0;
                        temp *= x_;
                        altered -= temp / 24.0;
                        temp *= x_;
                        altered += temp / 720.0;
                        temp *= x_;
                        altered -= temp / 40320.0;
                        temp *= x_;
                        altered += temp / 3628800.0;
                        altered *= if polarity < 0.0 { -1.0 } else { 1.0 };
                    }
                    input_sample_r += self.pear_c[FIG_R]
                        * (1.0 - f64::abs(self.pear_c[LEVL] - 1.0))
                        + altered * f64::abs(self.pear_c[LEVL] - 1.0);
                    x = i32::wrapping_add(x, 4);
                }
            }
            input_sample_l *= out;
            input_sample_r *= out;
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = 0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9549925859 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.7058208 + self.last_sample_l * 0.2609148;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = -0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9549925859 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.7058208 + self.last_sample_l * 0.2609148;
            }
            self.intermediate_l[spacing as usize] = input_sample_l;
            input_sample_l = self.last_sample_l;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = 0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9549925859 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.7058208 + self.last_sample_r * 0.2609148;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = -0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9549925859 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.7058208 + self.last_sample_r * 0.2609148;
            }
            self.intermediate_r[spacing as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
