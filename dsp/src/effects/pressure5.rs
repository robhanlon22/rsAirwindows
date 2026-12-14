//! Pressure5 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pressure5",
    "rsprs5",
    &[
        Parameter::new("Pressre", 0.0),
        Parameter::new("Speed", 0.25),
        Parameter::new("Mewines", 1.0),
        Parameter::new("PawClaw", 0.5),
        Parameter::new("Output", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
)
.with_latency(1);

const FIX_FREQ: usize = 0;
const FIX_RESO: usize = 1;
const FIX_A0: usize = 2;
const FIX_A1: usize = 3;
const FIX_A2: usize = 4;
const FIX_B1: usize = 5;
const FIX_B2: usize = 6;
const FIX_S_L1: i32 = 7;
const FIX_S_L2: usize = 8;
const FIX_S_R1: usize = 9;
const FIX_S_R2: usize = 10;
#[derive(Debug)]
struct State {
    mu_vary: f64,
    mu_attack: f64,
    mu_new_speed: f64,
    mu_speed_a: f64,
    mu_speed_b: f64,
    mu_coefficient_a: f64,
    mu_coefficient_b: f64,
    flip: bool,
    fix_a: [f64; 13],
    fix_b: [f64; 13],
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    slew_max: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mu_vary: 1.0,
            mu_attack: 0.0,
            mu_new_speed: 0.0,
            mu_speed_a: 10000.0,
            mu_speed_b: 10000.0,
            mu_coefficient_a: 1.0,
            mu_coefficient_b: 1.0,
            flip: false,
            fix_a: [0.0; 13],
            fix_b: [0.0; 13],
            last_sample_l: 0.0,
            intermediate_l: [0.0; 16],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 16],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
            slew_max: 0.0,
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
        let &[control_pressre, control_speed, control_mewines, control_paw_claw, control_output, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let threshold: f64 = 1.0 - f64::from(control_pressre) * 0.95;
        let mu_makeup_gain: f64 = 1.0 / threshold;
        let mut release = f64::powf(1.28 - f64::from(control_speed), 5.0) * 32768.0;
        let mut fastest = f64::sqrt(release);
        release /= overallscale;
        fastest /= overallscale;
        let mewiness_ref = f64::from(control_mewines);
        let paws_claws: f64 = -(f64::from(control_paw_claw) - 0.5) * 1.618033988749895;
        let output_gain = f64::powf(f64::from(control_output) * 2.0, 2.0);
        let wet = f64::from(control_dry_wet);
        self.fix_a[FIX_FREQ] = 24000.0 / sample_rate;
        self.fix_a[FIX_RESO] = 0.7071;
        let k = f64::tan(std::f64::consts::PI * self.fix_a[FIX_FREQ]);
        let norm: f64 = 1.0 / (1.0 + k / self.fix_a[FIX_RESO] + k * k);
        self.fix_a[FIX_A0] = k * k * norm;
        self.fix_a[FIX_A1] = 2.0 * self.fix_a[FIX_A0];
        self.fix_a[FIX_A2] = self.fix_a[FIX_A0];
        self.fix_a[FIX_B1] = 2.0 * (k * k - 1.0) * norm;
        self.fix_a[FIX_B2] = (1.0 - k / self.fix_a[FIX_RESO] + k * k) * norm;
        {
            let mut x: i32 = 0;
            while x < FIX_S_L1 {
                self.fix_b[x as usize] = self.fix_a[x as usize];
                x += 1;
            }
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= mu_makeup_gain;
            input_sample_r *= mu_makeup_gain;
            if self.fix_a[FIX_FREQ] < 0.4999 {
                let mut temp: f64 =
                    input_sample_l * self.fix_a[FIX_A0] + self.fix_a[FIX_S_L1 as usize];
                self.fix_a[FIX_S_L1 as usize] = input_sample_l * self.fix_a[FIX_A1]
                    - temp * self.fix_a[FIX_B1]
                    + self.fix_a[FIX_S_L2];
                self.fix_a[FIX_S_L2] =
                    input_sample_l * self.fix_a[FIX_A2] - temp * self.fix_a[FIX_B2];
                input_sample_l = temp;
                temp = input_sample_r * self.fix_a[FIX_A0] + self.fix_a[FIX_S_R1];
                self.fix_a[FIX_S_R1] = input_sample_r * self.fix_a[FIX_A1]
                    - temp * self.fix_a[FIX_B1]
                    + self.fix_a[FIX_S_R2];
                self.fix_a[FIX_S_R2] =
                    input_sample_r * self.fix_a[FIX_A2] - temp * self.fix_a[FIX_B2];
                input_sample_r = temp;
            }
            let mut input_sense = f64::abs(input_sample_l);
            if f64::abs(input_sample_r) > input_sense {
                input_sense = f64::abs(input_sample_r);
            }
            let mut mewiness = f64::sin(mewiness_ref + self.slew_max * paws_claws);
            let mut positivemu: bool = true;
            if mewiness < 0.0 {
                positivemu = false;
                mewiness = -mewiness;
            }
            if self.flip {
                if input_sense > threshold {
                    self.mu_vary = threshold / input_sense;
                    self.mu_attack = f64::sqrt(f64::abs(self.mu_speed_a));
                    self.mu_coefficient_a *= self.mu_attack - 1.0;
                    if self.mu_vary < threshold {
                        self.mu_coefficient_a += threshold;
                    } else {
                        self.mu_coefficient_a += self.mu_vary;
                    }
                    self.mu_coefficient_a /= self.mu_attack;
                } else {
                    self.mu_coefficient_a *= self.mu_speed_a * self.mu_speed_a - 1.0;
                    self.mu_coefficient_a += 1.0;
                    self.mu_coefficient_a /= self.mu_speed_a * self.mu_speed_a;
                }
                self.mu_new_speed = self.mu_speed_a * (self.mu_speed_a - 1.0);
                self.mu_new_speed = self.mu_new_speed + f64::abs(input_sense * release) + fastest;
                self.mu_speed_a = self.mu_new_speed / self.mu_speed_a;
            } else {
                if input_sense > threshold {
                    self.mu_vary = threshold / input_sense;
                    self.mu_attack = f64::sqrt(f64::abs(self.mu_speed_b));
                    self.mu_coefficient_b *= self.mu_attack - 1.0;
                    if self.mu_vary < threshold {
                        self.mu_coefficient_b += threshold;
                    } else {
                        self.mu_coefficient_b += self.mu_vary;
                    }
                    self.mu_coefficient_b /= self.mu_attack;
                } else {
                    self.mu_coefficient_b *= self.mu_speed_b * self.mu_speed_b - 1.0;
                    self.mu_coefficient_b += 1.0;
                    self.mu_coefficient_b /= self.mu_speed_b * self.mu_speed_b;
                }
                self.mu_new_speed = self.mu_speed_b * (self.mu_speed_b - 1.0);
                self.mu_new_speed = self.mu_new_speed + f64::abs(input_sense * release) + fastest;
                self.mu_speed_b = self.mu_new_speed / self.mu_speed_b;
            }
            let mut coefficient: f64;
            if self.flip {
                if positivemu {
                    coefficient = f64::powf(self.mu_coefficient_a, 2.0);
                } else {
                    coefficient = f64::sqrt(self.mu_coefficient_a);
                }
                coefficient = coefficient * mewiness + self.mu_coefficient_a * (1.0 - mewiness);
                input_sample_l *= coefficient;
                input_sample_r *= coefficient;
            } else {
                if positivemu {
                    coefficient = f64::powf(self.mu_coefficient_b, 2.0);
                } else {
                    coefficient = f64::sqrt(self.mu_coefficient_b);
                }
                coefficient = coefficient * mewiness + self.mu_coefficient_b * (1.0 - mewiness);
                input_sample_l *= coefficient;
                input_sample_r *= coefficient;
            }
            if output_gain != 1.0 {
                input_sample_l *= output_gain;
                input_sample_r *= output_gain;
            }
            self.flip = !self.flip;
            if self.fix_b[FIX_FREQ] < 0.49999 {
                let mut temp: f64 =
                    input_sample_l * self.fix_b[FIX_A0] + self.fix_b[FIX_S_L1 as usize];
                self.fix_b[FIX_S_L1 as usize] = input_sample_l * self.fix_b[FIX_A1]
                    - temp * self.fix_b[FIX_B1]
                    + self.fix_b[FIX_S_L2];
                self.fix_b[FIX_S_L2] =
                    input_sample_l * self.fix_b[FIX_A2] - temp * self.fix_b[FIX_B2];
                input_sample_l = temp;
                temp = input_sample_r * self.fix_b[FIX_A0] + self.fix_b[FIX_S_R1];
                self.fix_b[FIX_S_R1] = input_sample_r * self.fix_b[FIX_A1]
                    - temp * self.fix_b[FIX_B1]
                    + self.fix_b[FIX_S_R2];
                self.fix_b[FIX_S_R2] =
                    input_sample_r * self.fix_b[FIX_A2] - temp * self.fix_b[FIX_B2];
                input_sample_r = temp;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.slew_max = f64::abs(input_sample_l - self.last_sample_l);
            if self.slew_max < f64::abs(input_sample_r - self.last_sample_r) {
                self.slew_max = f64::abs(input_sample_r - self.last_sample_r);
            }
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
