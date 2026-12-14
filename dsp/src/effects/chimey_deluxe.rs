//! ChimeyDeluxe · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChimeyDeluxe",
    "rscdlx",
    &[
        Parameter::new("Hell", 0.5),
        Parameter::new("Fizz", 0.5),
        Parameter::new("Pick", 0.5),
        Parameter::new("Satan", 0.5),
        Parameter::new("Danger", 0.5),
        Parameter::new("Crtical", 0.5),
        Parameter::new("H Meat", 0.5),
        Parameter::new("L Meat", 0.5),
        Parameter::new("Swing", 0.5),
        Parameter::new("Rarely", 0.5),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_BL: usize = 1;
const BEZ_CL: usize = 2;
const BEZ_SAMP_L: usize = 5;
const BEZ_AR: usize = 6;
const BEZ_BR: usize = 7;
const BEZ_CR: usize = 8;
const BEZ_SAMP_R: usize = 11;
const BEZ_CYCLE: usize = 12;
const BEZ_TOTAL: i32 = 13;
#[derive(Debug)]
struct State {
    ang_sl: Box<[[f64; 15]]>,
    ang_al: Box<[[f64; 15]]>,
    ang_sr: Box<[[f64; 15]]>,
    ang_ar: Box<[[f64; 15]]>,
    ang_g: [f64; 15],
    bez_comp: Box<[[f64; 18]]>,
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
            ang_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sl), [0.0; 15], 18),
            ang_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_al), [0.0; 15], 18),
            ang_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sr), [0.0; 15], 18),
            ang_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_ar), [0.0; 15], 18),
            ang_g: [0.0; 15],
            bez_comp: crate::buffer(old.map(|s| &mut s.bez_comp), [0.0; 18], 13),
            noise: crate::noise::Stereo::default(),
        };
        {
            let mut x: i32 = 0;
            while x < 17 {
                {
                    let mut w: i32 = 0;
                    while w < BEZ_TOTAL {
                        state.bez_comp[w as usize][x as usize] = 0.0;
                        w += 1;
                    }
                }
                state.bez_comp[BEZ_CYCLE][x as usize] = 1.0;
                for y in 0i32..14 {
                    state.ang_sl[x as usize][y as usize] = 0.0;
                    state.ang_al[x as usize][y as usize] = 0.0;
                    state.ang_sr[x as usize][y as usize] = 0.0;
                    state.ang_ar[x as usize][y as usize] = 0.0;
                }
                x += 1;
            }
        }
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
        let &[control_hell, control_fizz, control_pick, control_satan, control_danger, control_crtical, control_h_meat, control_l_meat, control_swing, control_rarely] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut drive: f64 = 1.0;
        let mut pad: f64 = 1.0;
        self.ang_g[1] = (f64::from(control_hell) + 1.5) * 0.5;
        if pad > self.ang_g[1] {
            pad = self.ang_g[1];
        }
        if drive < self.ang_g[1] {
            drive = self.ang_g[1];
        }
        self.ang_g[0] = (1.0 + self.ang_g[1]) * 0.5;
        if self.ang_g[0] > self.ang_g[1] {
            self.ang_g[0] = self.ang_g[1];
        }
        self.ang_g[2] = (f64::from(control_fizz) + 1.5) * 0.5;
        if pad > self.ang_g[2] {
            pad = self.ang_g[2];
        }
        if drive < self.ang_g[2] {
            drive = self.ang_g[2];
        }
        self.ang_g[3] = (f64::from(control_pick) + 1.5) * 0.5;
        if pad > self.ang_g[3] {
            pad = self.ang_g[3];
        }
        if drive < self.ang_g[3] {
            drive = self.ang_g[3];
        }
        self.ang_g[4] = (f64::from(control_satan) + 1.5) * 0.5;
        if pad > self.ang_g[4] {
            pad = self.ang_g[4];
        }
        if drive < self.ang_g[4] {
            drive = self.ang_g[4];
        }
        self.ang_g[5] = (f64::from(control_danger) + 1.5) * 0.5;
        if pad > self.ang_g[5] {
            pad = self.ang_g[5];
        }
        if drive < self.ang_g[5] {
            drive = self.ang_g[5];
        }
        self.ang_g[6] = (f64::from(control_crtical) + 1.5) * 0.5;
        if pad > self.ang_g[6] {
            pad = self.ang_g[6];
        }
        if drive < self.ang_g[6] {
            drive = self.ang_g[6];
        }
        self.ang_g[7] = (f64::from(control_h_meat) + 1.5) * 0.5;
        if pad > self.ang_g[7] {
            pad = self.ang_g[7];
        }
        if drive < self.ang_g[7] {
            drive = self.ang_g[7];
        }
        self.ang_g[8] = (f64::from(control_l_meat) + 1.5) * 0.5;
        if pad > self.ang_g[8] {
            pad = self.ang_g[8];
        }
        if drive < self.ang_g[8] {
            drive = self.ang_g[8];
        }
        self.ang_g[9] = (f64::from(control_swing) + 1.5) * 0.5;
        if pad > self.ang_g[9] {
            pad = self.ang_g[9];
        }
        if drive < self.ang_g[9] {
            drive = self.ang_g[9];
        }
        self.ang_g[10] = (f64::from(control_rarely) + 1.5) * 0.5;
        if pad > self.ang_g[10] {
            pad = self.ang_g[10];
        }
        if drive < self.ang_g[10] {
            drive = self.ang_g[10];
        }
        self.ang_g[12] = {
            self.ang_g[11] = self.ang_g[10];
            self.ang_g[11]
        };
        if drive > 1.0 {
            drive = f64::powf(drive, drive * 2.0);
        }
        let tune: f64 = 0.618 + overallscale * 0.0055;
        let mut bez_rez: f64 = pad * drive * 0.0005 / overallscale;
        let bez_freq_fraction: i32 = (1.0 / bez_rez) as i32;
        let mut bez_freq_trim: f64 =
            f64::from(bez_freq_fraction) / (f64::from(bez_freq_fraction) + 1.0);
        bez_rez = 1.0 / f64::from(bez_freq_fraction);
        bez_freq_trim = 1.0 - bez_rez * bez_freq_trim;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut x: i32 = 0;
                while x < 16 {
                    let mut fr: f64 = 0.92 / overallscale + overallscale * 0.01;
                    let mut band_l: f64 = input_sample_l;
                    input_sample_l = 0.0;
                    let mut band_r: f64 = input_sample_r;
                    input_sample_r = 0.0;
                    for y in 0i32..12 {
                        self.ang_al[x as usize][y as usize] = self.ang_al[x as usize][y as usize]
                            * (1.0 - fr)
                            + (band_l - self.ang_sl[x as usize][y as usize]) * fr;
                        let temp_l: f64 = band_l;
                        band_l = (self.ang_sl[x as usize][y as usize]
                            + self.ang_al[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band_l * fr;
                        self.ang_sl[x as usize][y as usize] = (self.ang_sl[x as usize][y as usize]
                            + self.ang_al[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band_l * fr;
                        input_sample_l += (temp_l - band_l) * self.ang_g[y as usize];
                        self.ang_ar[x as usize][y as usize] = self.ang_ar[x as usize][y as usize]
                            * (1.0 - fr)
                            + (band_r - self.ang_sr[x as usize][y as usize]) * fr;
                        let temp_r: f64 = band_r;
                        band_r = (self.ang_sr[x as usize][y as usize]
                            + self.ang_ar[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band_r * fr;
                        self.ang_sr[x as usize][y as usize] = (self.ang_sr[x as usize][y as usize]
                            + self.ang_ar[x as usize][y as usize] * fr)
                            * (1.0 - fr)
                            + band_r * fr;
                        input_sample_r += (temp_r - band_r) * self.ang_g[y as usize];
                        fr *= tune;
                    }
                    input_sample_l += band_l;
                    input_sample_r += band_r;
                    self.bez_comp[BEZ_CYCLE][x as usize] += bez_rez;
                    self.bez_comp[BEZ_SAMP_L][x as usize] += f64::abs(input_sample_l) * bez_rez;
                    self.bez_comp[BEZ_SAMP_R][x as usize] += f64::abs(input_sample_r) * bez_rez;
                    if self.bez_comp[BEZ_CYCLE][x as usize] > 1.0 {
                        self.bez_comp[BEZ_CYCLE][x as usize] = 0.0;
                        self.bez_comp[BEZ_CL][x as usize] = self.bez_comp[BEZ_BL][x as usize];
                        self.bez_comp[BEZ_BL][x as usize] = self.bez_comp[BEZ_AL][x as usize];
                        self.bez_comp[BEZ_AL][x as usize] = self.bez_comp[BEZ_SAMP_L][x as usize];
                        self.bez_comp[BEZ_SAMP_L][x as usize] = 0.0;
                        self.bez_comp[BEZ_CR][x as usize] = self.bez_comp[BEZ_BR][x as usize];
                        self.bez_comp[BEZ_BR][x as usize] = self.bez_comp[BEZ_AR][x as usize];
                        self.bez_comp[BEZ_AR][x as usize] = self.bez_comp[BEZ_SAMP_R][x as usize];
                        self.bez_comp[BEZ_SAMP_R][x as usize] = 0.0;
                    }
                    let z: f64 = self.bez_comp[BEZ_CYCLE][x as usize] * bez_freq_trim;
                    let cbl: f64 = self.bez_comp[BEZ_CL][x as usize] * (1.0 - z)
                        + self.bez_comp[BEZ_BL][x as usize] * z;
                    let bal: f64 = self.bez_comp[BEZ_BL][x as usize] * (1.0 - z)
                        + self.bez_comp[BEZ_AL][x as usize] * z;
                    let mut cbal: f64 =
                        self.bez_comp[BEZ_BL][x as usize] + cbl * (1.0 - z) + bal * z;
                    let cbr: f64 = self.bez_comp[BEZ_CR][x as usize] * (1.0 - z)
                        + self.bez_comp[BEZ_BR][x as usize] * z;
                    let bar: f64 = self.bez_comp[BEZ_BR][x as usize] * (1.0 - z)
                        + self.bez_comp[BEZ_AR][x as usize] * z;
                    let mut cbar: f64 =
                        self.bez_comp[BEZ_BR][x as usize] + cbr * (1.0 - z) + bar * z;
                    cbal = (cbal * drive * 0.23).clamp(0.0, std::f64::consts::FRAC_PI_2);
                    cbar = (cbar * drive * 0.23).clamp(0.0, std::f64::consts::FRAC_PI_2);
                    input_sample_l *= 1.0 - f64::sin(cbal);
                    input_sample_r *= 1.0 - f64::sin(cbar);
                    x += 1;
                }
            }
            input_sample_l /= drive;
            input_sample_r /= drive;
            input_sample_l = (input_sample_l * pad).clamp(-1.0, 1.0);
            input_sample_r = (input_sample_r * pad).clamp(-1.0, 1.0);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
