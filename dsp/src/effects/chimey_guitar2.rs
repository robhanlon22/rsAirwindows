//! ChimeyGuitar2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChimeyGuitar2",
    "rscgts",
    &[
        Parameter::new("Compres", 0.6),
        Parameter::new("Presnce", 0.8),
        Parameter::new("High", 0.7),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.7),
        Parameter::new("Sub", 0.4),
        Parameter::new("HSpeakr", 0.8),
        Parameter::new("LSpeakr", 0.4),
        Parameter::new("Speed", 0.8),
        Parameter::new("Output", 0.8),
    ],
);

#[derive(Debug)]
struct State {
    ang_sl: Box<[[f64; 12]]>,
    ang_al: Box<[[f64; 12]]>,
    iir_h_position_l: [f64; 37],
    iir_h_angle_l: [f64; 37],
    iir_b_position_l: [f64; 37],
    iir_b_angle_l: [f64; 37],
    mu_comp_l: f64,
    mu_spd_l: f64,
    ang_sr: Box<[[f64; 12]]>,
    ang_ar: Box<[[f64; 12]]>,
    iir_h_position_r: [f64; 37],
    iir_h_angle_r: [f64; 37],
    iir_b_position_r: [f64; 37],
    iir_b_angle_r: [f64; 37],
    mu_comp_r: f64,
    mu_spd_r: f64,
    ang_g: [f64; 12],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            ang_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sl), [0.0; 12], 22),
            ang_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_al), [0.0; 12], 22),
            iir_h_position_l: [0.0; 37],
            iir_h_angle_l: [0.0; 37],
            iir_b_position_l: [0.0; 37],
            iir_b_angle_l: [0.0; 37],
            mu_comp_l: 1.0,
            mu_spd_l: 100.0,
            ang_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sr), [0.0; 12], 22),
            ang_ar: crate::buffer(old.map(|s| &mut s.ang_ar), [0.0; 12], 22),
            iir_h_position_r: [0.0; 37],
            iir_h_angle_r: [0.0; 37],
            iir_b_position_r: [0.0; 37],
            iir_b_angle_r: [0.0; 37],
            mu_comp_r: 1.0,
            mu_spd_r: 100.0,
            ang_g: [0.0; 12],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_compres, control_presnce, control_high, control_mid, control_low, control_sub, control_h_speakr, control_l_speakr, control_speed, control_output] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let poles: i32 = (f64::powf(f64::from(control_compres), 3.0) * 20.0) as i32;
        let threshold: f64 = 1.0 - f64::powf(f64::from(control_compres) * 0.9, 2.0);
        self.ang_g[0] = f64::sqrt(f64::from(control_presnce) * 2.0);
        self.ang_g[2] = f64::sqrt(f64::from(control_high) * 2.0);
        self.ang_g[4] = f64::sqrt(f64::from(control_mid) * 2.0);
        self.ang_g[6] = f64::sqrt(f64::from(control_low) * 2.0);
        self.ang_g[8] = f64::sqrt(f64::from(control_sub) * 2.0);
        self.ang_g[1] = (self.ang_g[0] + self.ang_g[2]) * 0.5;
        self.ang_g[3] = (self.ang_g[2] + self.ang_g[4]) * 0.5;
        self.ang_g[5] = (self.ang_g[4] + self.ang_g[6]) * 0.5;
        self.ang_g[7] = (self.ang_g[6] + self.ang_g[8]) * 0.5;
        self.ang_g[9] = self.ang_g[8];
        let h_freq = f64::powf(f64::from(control_h_speakr), overallscale);
        let l_freq = f64::powf(f64::from(control_l_speakr), overallscale + 3.0);
        let adj_spd = (f64::from(control_speed) * 180.0 + 20.0) * overallscale;
        let output = f64::from(control_output);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut x: i32 = 0;
                while x < poles {
                    let mut fr: f64 = 0.9 / overallscale;
                    let mut band: f64 = input_sample_l;
                    input_sample_l = 0.0;
                    for y in 0i32..9 {
                        self.ang_al[x as usize][y as usize] = self.ang_al[x as usize][y as usize]
                            * (1.0 - fr)
                            + (band - self.ang_sl[x as usize][y as usize]) * fr;
                        let temp: f64 = band;
                        band = (self.ang_sl[x as usize][y as usize]
                            + self.ang_al[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band * fr;
                        self.ang_sl[x as usize][y as usize] = (self.ang_sl[x as usize][y as usize]
                            + self.ang_al[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band * fr;
                        input_sample_l += (temp - band) * self.ang_g[y as usize];
                        fr *= 0.618033988749894;
                    }
                    input_sample_l += band * self.ang_g[9];
                    input_sample_l *= self.mu_comp_l / threshold;
                    if f64::abs(input_sample_l) > threshold {
                        self.mu_comp_l *= self.mu_spd_l;
                        if threshold / f64::abs(input_sample_l) < threshold {
                            self.mu_comp_l += threshold * f64::abs(input_sample_l);
                        } else {
                            self.mu_comp_l -= threshold / f64::abs(input_sample_l);
                        }
                        self.mu_comp_l /= self.mu_spd_l;
                    } else {
                        self.mu_comp_l *= self.mu_spd_l * self.mu_spd_l;
                        self.mu_comp_l += 1.1 + threshold - f64::abs(input_sample_l);
                        self.mu_comp_l /= self.mu_spd_l * self.mu_spd_l;
                    }
                    self.mu_comp_l = f64::max(f64::min(self.mu_comp_l, 1.0), threshold);
                    input_sample_l *= self.mu_comp_l * self.mu_comp_l;
                    self.mu_spd_l = f64::max(
                        f64::min(
                            (self.mu_spd_l * (self.mu_spd_l - 1.0)
                                + f64::abs(input_sample_l * adj_spd))
                                / self.mu_spd_l,
                            adj_spd * 2.0,
                        ),
                        adj_spd,
                    );
                    x += 1;
                }
            }
            input_sample_l = f64::sin(
                input_sample_l.clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
            );
            let mut low_sample: f64 = input_sample_l;
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + l_freq * 32.0 {
                    self.iir_b_angle_l[count as usize] = self.iir_b_angle_l[count as usize]
                        * (1.0 - l_freq)
                        + (low_sample - self.iir_b_position_l[count as usize]) * l_freq;
                    low_sample = (self.iir_b_position_l[count as usize]
                        + self.iir_b_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample * l_freq;
                    self.iir_b_position_l[count as usize] = (self.iir_b_position_l[count as usize]
                        + self.iir_b_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample * l_freq;
                    input_sample_l -= low_sample * (1.0 / (3.0 + l_freq * 32.0));
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + h_freq * 32.0 {
                    self.iir_h_angle_l[count as usize] = self.iir_h_angle_l[count as usize]
                        * (1.0 - h_freq)
                        + (input_sample_l - self.iir_h_position_l[count as usize]) * h_freq;
                    input_sample_l = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_l * h_freq;
                    self.iir_h_position_l[count as usize] = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_l * h_freq;
                    count += 1;
                }
            }
            input_sample_l *= output;
            {
                let mut x: i32 = 0;
                while x < poles {
                    let mut fr: f64 = 0.9 / overallscale;
                    let mut band: f64 = input_sample_r;
                    input_sample_r = 0.0;
                    for y in 0i32..9 {
                        self.ang_ar[x as usize][y as usize] = self.ang_ar[x as usize][y as usize]
                            * (1.0 - fr)
                            + (band - self.ang_sr[x as usize][y as usize]) * fr;
                        let temp: f64 = band;
                        band = (self.ang_sr[x as usize][y as usize]
                            + self.ang_ar[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band * fr;
                        self.ang_sr[x as usize][y as usize] = (self.ang_sr[x as usize][y as usize]
                            + self.ang_ar[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band * fr;
                        input_sample_r += (temp - band) * self.ang_g[y as usize];
                        fr *= 0.618033988749894;
                    }
                    input_sample_r += band * self.ang_g[9];
                    input_sample_r *= self.mu_comp_r / threshold;
                    if f64::abs(input_sample_r) > threshold {
                        self.mu_comp_r *= self.mu_spd_r;
                        if threshold / f64::abs(input_sample_r) < threshold {
                            self.mu_comp_r += threshold * f64::abs(input_sample_r);
                        } else {
                            self.mu_comp_r -= threshold / f64::abs(input_sample_r);
                        }
                        self.mu_comp_r /= self.mu_spd_r;
                    } else {
                        self.mu_comp_r *= self.mu_spd_r * self.mu_spd_r;
                        self.mu_comp_r += 1.1 + threshold - f64::abs(input_sample_r);
                        self.mu_comp_r /= self.mu_spd_r * self.mu_spd_r;
                    }
                    self.mu_comp_r = f64::max(f64::min(self.mu_comp_r, 1.0), threshold);
                    input_sample_r *= self.mu_comp_r * self.mu_comp_r;
                    self.mu_spd_r = f64::max(
                        f64::min(
                            (self.mu_spd_r * (self.mu_spd_r - 1.0)
                                + f64::abs(input_sample_r * adj_spd))
                                / self.mu_spd_r,
                            adj_spd * 2.0,
                        ),
                        adj_spd,
                    );
                    x += 1;
                }
            }
            input_sample_r = f64::sin(
                input_sample_r.clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
            );
            low_sample = input_sample_r;
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + l_freq * 32.0 {
                    self.iir_b_angle_r[count as usize] = self.iir_b_angle_r[count as usize]
                        * (1.0 - l_freq)
                        + (low_sample - self.iir_b_position_r[count as usize]) * l_freq;
                    low_sample = (self.iir_b_position_r[count as usize]
                        + self.iir_b_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample * l_freq;
                    self.iir_b_position_r[count as usize] = (self.iir_b_position_r[count as usize]
                        + self.iir_b_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + low_sample * l_freq;
                    input_sample_r -= low_sample * (1.0 / (3.0 + l_freq * 32.0));
                    count += 1;
                }
            }
            {
                let mut count: i32 = 0;
                while f64::from(count) < 3.0 + h_freq * 32.0 {
                    self.iir_h_angle_r[count as usize] = self.iir_h_angle_r[count as usize]
                        * (1.0 - h_freq)
                        + (input_sample_r - self.iir_h_position_r[count as usize]) * h_freq;
                    input_sample_r = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_r * h_freq;
                    self.iir_h_position_r[count as usize] = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + input_sample_r * h_freq;
                    count += 1;
                }
            }
            input_sample_r *= output;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
