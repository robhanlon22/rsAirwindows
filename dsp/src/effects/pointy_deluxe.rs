//! PointyDeluxe · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PointyDeluxe",
    "rspdlx",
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
)
.with_latency(1);

#[derive(Debug)]
struct State {
    ang_sl: Box<[[f64; 16]]>,
    ang_al: Box<[[f64; 16]]>,
    ang_sr: Box<[[f64; 16]]>,
    ang_ar: Box<[[f64; 16]]>,
    ang_g: [f64; 16],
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

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            ang_sl: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sl), [0.0; 16], 18),
            ang_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_al), [0.0; 16], 18),
            ang_sr: crate::buffer(old.as_deref_mut().map(|s| &mut s.ang_sr), [0.0; 16], 18),
            ang_ar: crate::buffer(old.map(|s| &mut s.ang_ar), [0.0; 16], 18),
            ang_g: [0.0; 16],
            last_sample_l: 0.0,
            intermediate_l: [0.0; 16],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 16],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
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
        let &[control_hell, control_fizz, control_pick, control_satan, control_danger, control_crtical, control_h_meat, control_l_meat, control_swing, control_rarely] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut drive: f64 = 1.0;
        let mut pad: f64 = 1.0;
        self.ang_g[1] = f64::sqrt(f64::from(control_hell) * 2.0);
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
        self.ang_g[2] = f64::sqrt(f64::from(control_fizz) * 2.0);
        if pad > self.ang_g[2] {
            pad = self.ang_g[2];
        }
        if drive < self.ang_g[2] {
            drive = self.ang_g[2];
        }
        self.ang_g[3] = f64::sqrt(f64::from(control_pick) * 2.0);
        if pad > self.ang_g[3] {
            pad = self.ang_g[3];
        }
        if drive < self.ang_g[3] {
            drive = self.ang_g[3];
        }
        self.ang_g[4] = f64::sqrt(f64::from(control_satan) * 2.0);
        if pad > self.ang_g[4] {
            pad = self.ang_g[4];
        }
        if drive < self.ang_g[4] {
            drive = self.ang_g[4];
        }
        self.ang_g[5] = f64::sqrt(f64::from(control_danger) * 2.0);
        if pad > self.ang_g[5] {
            pad = self.ang_g[5];
        }
        if drive < self.ang_g[5] {
            drive = self.ang_g[5];
        }
        self.ang_g[6] = f64::sqrt(f64::from(control_crtical) * 2.0);
        if pad > self.ang_g[6] {
            pad = self.ang_g[6];
        }
        if drive < self.ang_g[6] {
            drive = self.ang_g[6];
        }
        self.ang_g[7] = f64::sqrt(f64::from(control_h_meat) * 2.0);
        if pad > self.ang_g[7] {
            pad = self.ang_g[7];
        }
        if drive < self.ang_g[7] {
            drive = self.ang_g[7];
        }
        self.ang_g[8] = f64::sqrt(f64::from(control_l_meat) * 2.0);
        if pad > self.ang_g[8] {
            pad = self.ang_g[8];
        }
        if drive < self.ang_g[8] {
            drive = self.ang_g[8];
        }
        self.ang_g[9] = f64::sqrt(f64::from(control_swing) * 2.0);
        if pad > self.ang_g[9] {
            pad = self.ang_g[9];
        }
        if drive < self.ang_g[9] {
            drive = self.ang_g[9];
        }
        self.ang_g[10] = f64::sqrt(f64::from(control_rarely) * 2.0);
        if pad > self.ang_g[10] {
            pad = self.ang_g[10];
        }
        if drive < self.ang_g[10] {
            drive = self.ang_g[10];
        }
        self.ang_g[11] = 1.0;
        self.ang_g[12] = 1.0;
        pad = f64::sqrt(pad);
        let poles: i32 = (drive * 11.0) as i32;
        let tune: f64 = 0.618 + overallscale * 0.0055;
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut x: i32 = 0;
                while x < poles {
                    let mut fr: f64 = 0.92 / overallscale + overallscale * 0.01;
                    let mut band: f64 = input_sample_l;
                    input_sample_l = 0.0;
                    for y in 0i32..12 {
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
                        fr *= tune;
                    }
                    input_sample_l += band;
                    input_sample_l *= drive;
                    input_sample_l -= (input_sample_l
                        * (f64::abs(input_sample_l) * 0.654)
                        * (f64::abs(input_sample_l) * 0.654))
                        .clamp(-1.0, 1.0);
                    fr = 0.92 / overallscale + overallscale * 0.01;
                    band = input_sample_r;
                    input_sample_r = 0.0;
                    for y in 0i32..12 {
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
                        fr *= tune;
                    }
                    input_sample_r += band;
                    input_sample_r *= drive;
                    input_sample_r -= (input_sample_r
                        * (f64::abs(input_sample_r) * 0.654)
                        * (f64::abs(input_sample_r) * 0.654))
                        .clamp(-1.0, 1.0);
                    x += 1;
                }
            }
            if pad < 1.0 {
                input_sample_l *= pad;
                input_sample_r *= pad;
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
