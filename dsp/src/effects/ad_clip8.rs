//! ADClip8 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&[
    "Normal", "Atten", "Clips", "Afterbr", "Explode", "Nuke", "Apocaly", "Apothes",
]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ADClip8",
    "rsadcs",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Ceiling", 0.883),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: [f64; 8],
    intermediate_l: [[f64; 8]; 16],
    was_pos_clip_l: [bool; 8],
    was_neg_clip_l: [bool; 8],
    last_sample_r: [f64; 8],
    intermediate_r: [[f64; 8]; 16],
    was_pos_clip_r: [bool; 8],
    was_neg_clip_r: [bool; 8],
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            last_sample_l: [0.0; 8],
            intermediate_l: [[0.0; 8]; 16],
            was_pos_clip_l: [false; 8],
            was_neg_clip_l: [false; 8],
            last_sample_r: [0.0; 8],
            intermediate_r: [[0.0; 8]; 16],
            was_pos_clip_r: [false; 8],
            was_neg_clip_r: [false; 8],
        };
        {
            let mut stage: i32 = 0;
            while stage < 8 {
                state.last_sample_l[stage as usize] = 0.0;
                state.last_sample_r[stage as usize] = 0.0;
                state.was_pos_clip_l[stage as usize] = false;
                state.was_pos_clip_r[stage as usize] = false;
                state.was_neg_clip_l[stage as usize] = false;
                state.was_neg_clip_r[stage as usize] = false;
                for x in 0i32..16 {
                    state.intermediate_l[x as usize][stage as usize] = 0.0;
                    state.intermediate_r[x as usize][stage as usize] = 0.0;
                }
                stage += 1;
            }
        }
        state
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_ceiling, control_mode] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let mut input_gain = f64::powf(10.0, f64::from(control_boost) * 18.0 / 20.0);
        let ceiling: f64 = (1.0 + f64::from(control_ceiling) * 0.23594733) * 0.5;
        let mode = MODES.index(control_mode) as i32 + 1;
        let mut stage_setting: i32 = mode - 2;
        if stage_setting < 1 {
            stage_setting = 1;
        }
        input_gain = (input_gain - 1.0) / f64::from(stage_setting) + 1.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut overshoot_l: f64 = 0.0;
            let mut overshoot_r: f64 = 0.0;
            input_sample_l *= 1.618033988749894;
            input_sample_r *= 1.618033988749894;
            {
                let mut stage: i32 = 0;
                while stage < stage_setting {
                    if input_gain != 1.0 {
                        input_sample_l *= input_gain;
                        input_sample_r *= input_gain;
                    }
                    if stage == 0 {
                        overshoot_l = f64::abs(input_sample_l) - 1.618033988749894;
                        if overshoot_l < 0.0 {
                            overshoot_l = 0.0;
                        }
                        overshoot_r = f64::abs(input_sample_r) - 1.618033988749894;
                        if overshoot_r < 0.0 {
                            overshoot_r = 0.0;
                        }
                    }
                    input_sample_l = input_sample_l.clamp(-4.0, 4.0);
                    if input_sample_l - self.last_sample_l[stage as usize] > 0.618033988749894 {
                        input_sample_l = self.last_sample_l[stage as usize] + 0.618033988749894;
                    }
                    if input_sample_l - self.last_sample_l[stage as usize] < -0.618033988749894 {
                        input_sample_l = self.last_sample_l[stage as usize] - 0.618033988749894;
                    }
                    input_sample_r = input_sample_r.clamp(-4.0, 4.0);
                    if input_sample_r - self.last_sample_r[stage as usize] > 0.618033988749894 {
                        input_sample_r = self.last_sample_r[stage as usize] + 0.618033988749894;
                    }
                    if input_sample_r - self.last_sample_r[stage as usize] < -0.618033988749894 {
                        input_sample_r = self.last_sample_r[stage as usize] - 0.618033988749894;
                    }
                    if i32::from(self.was_pos_clip_l[stage as usize]) == i32::from(true) {
                        if input_sample_l < self.last_sample_l[stage as usize] {
                            self.last_sample_l[stage as usize] =
                                1.0 + input_sample_l * 0.381966011250105;
                        } else {
                            self.last_sample_l[stage as usize] = 0.618033988749894
                                + self.last_sample_l[stage as usize] * 0.618033988749894;
                        }
                    }
                    self.was_pos_clip_l[stage as usize] = false;
                    if input_sample_l > 1.618033988749894 {
                        self.was_pos_clip_l[stage as usize] = true;
                        input_sample_l =
                            1.0 + self.last_sample_l[stage as usize] * 0.381966011250105;
                    }
                    if i32::from(self.was_neg_clip_l[stage as usize]) == i32::from(true) {
                        if input_sample_l > self.last_sample_l[stage as usize] {
                            self.last_sample_l[stage as usize] =
                                -1.0 + input_sample_l * 0.381966011250105;
                        } else {
                            self.last_sample_l[stage as usize] = -0.618033988749894
                                + self.last_sample_l[stage as usize] * 0.618033988749894;
                        }
                    }
                    self.was_neg_clip_l[stage as usize] = false;
                    if input_sample_l < -1.618033988749894 {
                        self.was_neg_clip_l[stage as usize] = true;
                        input_sample_l =
                            -1.0 + self.last_sample_l[stage as usize] * 0.381966011250105;
                    }
                    self.intermediate_l[spacing as usize][stage as usize] = input_sample_l;
                    input_sample_l = self.last_sample_l[stage as usize];
                    {
                        let mut x: i32 = spacing;
                        while x > 0 {
                            self.intermediate_l[(x - 1) as usize][stage as usize] =
                                self.intermediate_l[x as usize][stage as usize];
                            x -= 1;
                        }
                    }
                    self.last_sample_l[stage as usize] = self.intermediate_l[0][stage as usize];
                    if i32::from(self.was_pos_clip_r[stage as usize]) == i32::from(true) {
                        if input_sample_r < self.last_sample_r[stage as usize] {
                            self.last_sample_r[stage as usize] =
                                1.0 + input_sample_r * 0.381966011250105;
                        } else {
                            self.last_sample_r[stage as usize] = 0.618033988749894
                                + self.last_sample_r[stage as usize] * 0.618033988749894;
                        }
                    }
                    self.was_pos_clip_r[stage as usize] = false;
                    if input_sample_r > 1.618033988749894 {
                        self.was_pos_clip_r[stage as usize] = true;
                        input_sample_r =
                            1.0 + self.last_sample_r[stage as usize] * 0.381966011250105;
                    }
                    if i32::from(self.was_neg_clip_r[stage as usize]) == i32::from(true) {
                        if input_sample_r > self.last_sample_r[stage as usize] {
                            self.last_sample_r[stage as usize] =
                                -1.0 + input_sample_r * 0.381966011250105;
                        } else {
                            self.last_sample_r[stage as usize] = -0.618033988749894
                                + self.last_sample_r[stage as usize] * 0.618033988749894;
                        }
                    }
                    self.was_neg_clip_r[stage as usize] = false;
                    if input_sample_r < -1.618033988749894 {
                        self.was_neg_clip_r[stage as usize] = true;
                        input_sample_r =
                            -1.0 + self.last_sample_r[stage as usize] * 0.381966011250105;
                    }
                    self.intermediate_r[spacing as usize][stage as usize] = input_sample_r;
                    input_sample_r = self.last_sample_r[stage as usize];
                    {
                        let mut x: i32 = spacing;
                        while x > 0 {
                            self.intermediate_r[(x - 1) as usize][stage as usize] =
                                self.intermediate_r[x as usize][stage as usize];
                            x -= 1;
                        }
                    }
                    self.last_sample_r[stage as usize] = self.intermediate_r[0][stage as usize];
                    stage += 1;
                }
            }
            match mode {
                1 => {}
                2 => {
                    input_sample_l /= input_gain;
                    input_sample_r /= input_gain;
                }
                3 => {
                    input_sample_l = overshoot_l;
                    input_sample_r = overshoot_r;
                }
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                _ => {}
            }
            input_sample_l *= ceiling;
            input_sample_r *= ceiling;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
