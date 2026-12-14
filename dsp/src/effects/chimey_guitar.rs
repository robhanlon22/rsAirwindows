//! ChimeyGuitar · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChimeyGuitar",
    "rscgtr",
    &[
        Parameter::new("Compres", 0.5),
        Parameter::new("Presnce", 0.8),
        Parameter::new("High", 0.7),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.7),
        Parameter::new("Sub", 0.4),
        Parameter::new("HSpeakr", 0.8),
        Parameter::new("LSpeakr", 0.4),
        Parameter::new("Speed", 0.3),
        Parameter::new("Output", 1.0),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_BL: usize = 1;
const BEZ_CL: usize = 2;
const BEZ_SAMP_L: usize = 5;
const BEZ_CYCLE_L: usize = 6;
const BEZ_AR: usize = 7;
const BEZ_BR: usize = 8;
const BEZ_CR: usize = 9;
const BEZ_SAMP_R: usize = 12;
const BEZ_CYCLE_R: usize = 13;
const BEZ_TOTAL: i32 = 14;
#[derive(Debug)]
struct State {
    ang_sl: Box<[[f64; 12]]>,
    ang_al: Box<[[f64; 12]]>,
    iir_h_position_l: [f64; 37],
    iir_h_angle_l: [f64; 37],
    iir_b_position_l: [f64; 37],
    iir_b_angle_l: [f64; 37],
    ang_sr: Box<[[f64; 12]]>,
    ang_ar: Box<[[f64; 12]]>,
    iir_h_position_r: [f64; 37],
    iir_h_angle_r: [f64; 37],
    iir_b_position_r: [f64; 37],
    iir_b_angle_r: [f64; 37],
    ang_g: [f64; 12],
    bez_comp: Box<[[f64; 12]]>,
    bez_rez_a: f64,
    bez_rez_b: f64,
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
            ang_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sl), [0.0; 12], 22),
            ang_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_al), [0.0; 12], 22),
            iir_h_position_l: [0.0; 37],
            iir_h_angle_l: [0.0; 37],
            iir_b_position_l: [0.0; 37],
            iir_b_angle_l: [0.0; 37],
            ang_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sr), [0.0; 12], 22),
            ang_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_ar), [0.0; 12], 22),
            iir_h_position_r: [0.0; 37],
            iir_h_angle_r: [0.0; 37],
            iir_b_position_r: [0.0; 37],
            iir_b_angle_r: [0.0; 37],
            ang_g: [0.0; 12],
            bez_comp: crate::buffer(old.map(|s| &mut s.bez_comp), [0.0; 12], 14),
            bez_rez_a: 0.0,
            bez_rez_b: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        {
            let mut y: i32 = 0;
            while y < 11 {
                state.ang_g[y as usize] = 0.0;
                {
                    let mut x: i32 = 0;
                    while x < BEZ_TOTAL {
                        state.bez_comp[x as usize][y as usize] = 0.0;
                        x += 1;
                    }
                }
                state.bez_comp[BEZ_CYCLE_L][y as usize] = 1.0;
                state.bez_comp[BEZ_CYCLE_R][y as usize] = 1.0;
                y += 1;
            }
        }
        state.bez_rez_b = 0.0002;
        state.bez_rez_a = state.bez_rez_b;
        state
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
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let poles: i32 = (f64::powf(f64::from(control_compres), 2.0) * 20.0) as i32;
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
        self.bez_rez_a = self.bez_rez_b;
        self.bez_rez_b = (f64::powf(f64::from(control_speed), 4.0) * 0.5 + 0.0002) / overallscale;
        if self.bez_rez_b > 1.0 {
            self.bez_rez_b = 1.0;
        }
        let output = f64::from(control_output);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let bez_rez: f64 = self.bez_rez_a * temp + self.bez_rez_b * (1.0 - temp);
            let mut cbal: f64 = 0.0;
            {
                let mut x: i32 = 0;
                while x < poles {
                    let mut fr: f64 = 0.9 / overallscale;
                    let mut band: f64 = input_sample_l;
                    input_sample_l = 0.0;
                    {
                        let mut y: i32 = 0;
                        while y < 9 {
                            self.ang_al[x as usize][y as usize] =
                                self.ang_al[x as usize][y as usize] * (1.0 - fr)
                                    + (band - self.ang_sl[x as usize][y as usize]) * fr;
                            let temp: f64 = band;
                            band = (self.ang_sl[x as usize][y as usize]
                                + self.ang_al[x as usize][y as usize] * fr)
                                * (1.0 - fr)
                                + band * fr;
                            self.ang_sl[x as usize][y as usize] = (self.ang_sl[x as usize]
                                [y as usize]
                                + self.ang_al[x as usize][y as usize] * fr)
                                * (1.0 - fr)
                                + band * fr;
                            input_sample_l += (temp - band) * self.ang_g[y as usize];
                            fr *= 0.618033988749894;
                            self.bez_comp[BEZ_CYCLE_L][y as usize] += bez_rez;
                            self.bez_comp[BEZ_SAMP_L][y as usize] +=
                                f64::abs(input_sample_l) * bez_rez;
                            if self.bez_comp[BEZ_CYCLE_L][y as usize] > 1.0 {
                                self.bez_comp[BEZ_CYCLE_L][y as usize] -= 1.0;
                                self.bez_comp[BEZ_CL][y as usize] =
                                    self.bez_comp[BEZ_BL][y as usize];
                                self.bez_comp[BEZ_BL][y as usize] =
                                    self.bez_comp[BEZ_AL][y as usize];
                                self.bez_comp[BEZ_AL][y as usize] =
                                    self.bez_comp[BEZ_SAMP_L][y as usize];
                                self.bez_comp[BEZ_SAMP_L][y as usize] = 0.0;
                            }
                            let cbl: f64 = self.bez_comp[BEZ_CL][y as usize]
                                * (1.0 - self.bez_comp[BEZ_CYCLE_L][y as usize])
                                + self.bez_comp[BEZ_BL][y as usize]
                                    * self.bez_comp[BEZ_CYCLE_L][y as usize];
                            let bal: f64 = self.bez_comp[BEZ_BL][y as usize]
                                * (1.0 - self.bez_comp[BEZ_CYCLE_L][y as usize])
                                + self.bez_comp[BEZ_AL][y as usize]
                                    * self.bez_comp[BEZ_CYCLE_L][y as usize];
                            cbal += (self.bez_comp[BEZ_BL][y as usize]
                                + cbl * (1.0 - self.bez_comp[BEZ_CYCLE_L][y as usize])
                                + bal * self.bez_comp[BEZ_CYCLE_L][y as usize])
                                * 0.5;
                            input_sample_l *= 1.0 - f64::min(cbal * 0.01, 1.0);
                            y += 1;
                        }
                    }
                    input_sample_l += band * self.ang_g[9];
                    x += 1;
                }
            }
            input_sample_l = f64::sin(input_sample_l);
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
            let mut cbar: f64 = 0.0;
            {
                let mut x: i32 = 0;
                while x < poles {
                    let mut fr: f64 = 0.9 / overallscale;
                    let mut band: f64 = input_sample_r;
                    input_sample_r = 0.0;
                    {
                        let mut y: i32 = 0;
                        while y < 9 {
                            self.ang_ar[x as usize][y as usize] =
                                self.ang_ar[x as usize][y as usize] * (1.0 - fr)
                                    + (band - self.ang_sr[x as usize][y as usize]) * fr;
                            let temp: f64 = band;
                            band = (self.ang_sr[x as usize][y as usize]
                                + self.ang_ar[x as usize][y as usize] * fr)
                                * (1.0 - fr)
                                + band * fr;
                            self.ang_sr[x as usize][y as usize] = (self.ang_sr[x as usize]
                                [y as usize]
                                + self.ang_ar[x as usize][y as usize] * fr)
                                * (1.0 - fr)
                                + band * fr;
                            input_sample_r += (temp - band) * self.ang_g[y as usize];
                            fr *= 0.618033988749894;
                            self.bez_comp[BEZ_CYCLE_R][y as usize] += bez_rez;
                            self.bez_comp[BEZ_SAMP_R][y as usize] +=
                                f64::abs(input_sample_r) * bez_rez;
                            if self.bez_comp[BEZ_CYCLE_R][y as usize] > 1.0 {
                                self.bez_comp[BEZ_CYCLE_R][y as usize] -= 1.0;
                                self.bez_comp[BEZ_CR][y as usize] =
                                    self.bez_comp[BEZ_BR][y as usize];
                                self.bez_comp[BEZ_BR][y as usize] =
                                    self.bez_comp[BEZ_AR][y as usize];
                                self.bez_comp[BEZ_AR][y as usize] =
                                    self.bez_comp[BEZ_SAMP_R][y as usize];
                                self.bez_comp[BEZ_SAMP_R][y as usize] = 0.0;
                            }
                            let cbr: f64 = self.bez_comp[BEZ_CR][y as usize]
                                * (1.0 - self.bez_comp[BEZ_CYCLE_R][y as usize])
                                + self.bez_comp[BEZ_BR][y as usize]
                                    * self.bez_comp[BEZ_CYCLE_R][y as usize];
                            let bar: f64 = self.bez_comp[BEZ_BR][y as usize]
                                * (1.0 - self.bez_comp[BEZ_CYCLE_R][y as usize])
                                + self.bez_comp[BEZ_AR][y as usize]
                                    * self.bez_comp[BEZ_CYCLE_R][y as usize];
                            cbar += (self.bez_comp[BEZ_BR][y as usize]
                                + cbr * (1.0 - self.bez_comp[BEZ_CYCLE_R][y as usize])
                                + bar * self.bez_comp[BEZ_CYCLE_R][y as usize])
                                * 0.5;
                            input_sample_r *= 1.0 - f64::min(cbar * 0.01, 1.0);
                            y += 1;
                        }
                    }
                    input_sample_r += band * self.ang_g[9];
                    x += 1;
                }
            }
            input_sample_r = f64::sin(input_sample_r);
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
