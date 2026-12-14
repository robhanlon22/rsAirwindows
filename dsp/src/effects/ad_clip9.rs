//! ADClip9 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Boost", "Match", "ClipOnly"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ADClip9",
    "rsadct",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Match", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Noise", 0.7),
        Parameter::new("Ceiling", 0.75),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
)
.with_latency(1);

#[derive(Debug)]
struct State {
    last_sample_l: f64,
    last_dry_l: f64,
    intermediate_l: [f64; 18],
    slew_l: [f64; 34],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    last_dry_r: f64,
    intermediate_r: [f64; 18],
    slew_r: [f64; 34],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last_sample_l: 0.0,
            last_dry_l: 0.0,
            intermediate_l: [0.0; 18],
            slew_l: [0.0; 34],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            last_dry_r: 0.0,
            intermediate_r: [0.0; 18],
            slew_r: [0.0; 34],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_match_val, control_noise, control_ceiling, control_mode] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let input_gain = f64::powf(10.0, f64::from(control_boost) * 18.0 / 20.0);
        let match_val = f64::powf(10.0, f64::from(control_match_val) * 18.0 / 20.0);
        let noise_level: f64 = 1.0 - f64::powf(1.0 - f64::from(control_noise), 2.0);
        let ceiling: f64 = 1.0 - f64::powf(1.0 - f64::from(control_ceiling), 2.0);
        let mode = MODES.index(control_mode) + 1;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            match mode {
                1 => {
                    input_sample_l *= input_gain;
                    input_sample_r *= input_gain;
                }
                2 => {
                    input_sample_l *= match_val;
                    input_sample_r *= match_val;
                }
                3 => {
                    input_sample_l *= input_gain;
                    input_sample_r *= input_gain;
                }
                _ => {}
            }
            let overshoot_l: f64 = self.last_dry_l;
            self.last_dry_l = input_sample_l;
            let overshoot_r: f64 = self.last_dry_r;
            self.last_dry_r = input_sample_r;
            let mut noise: f64 =
                1.0 - f64::from(self.noise.left) / crate::noise::UINT_MAX * (1.0 - noise_level);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = noise_level * noise + input_sample_l * (1.0 - noise);
                } else {
                    self.last_sample_l = ceiling;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > noise_level {
                self.was_pos_clip_l = true;
                input_sample_l = noise_level * noise + self.last_sample_l * (1.0 - noise);
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -noise_level * noise + input_sample_l * (1.0 - noise);
                } else {
                    self.last_sample_l = -ceiling;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -noise_level {
                self.was_neg_clip_l = true;
                input_sample_l = -noise_level * noise + self.last_sample_l * (1.0 - noise);
            }
            self.slew_l[i32::wrapping_mul(spacing, 2) as usize] =
                f64::abs(self.last_sample_l - input_sample_l);
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x > 0 {
                    self.slew_l[(x - 1) as usize] = self.slew_l[x as usize];
                    x -= 1;
                }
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
            if self.was_pos_clip_l || self.was_neg_clip_l {
                {
                    let mut x: i32 = spacing;
                    while x > 0 {
                        self.last_sample_l += self.intermediate_l[x as usize];
                        x -= 1;
                    }
                }
                self.last_sample_l /= f64::from(spacing);
            }
            let mut final_slew: f64 = 0.0;
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x >= 0 {
                    if final_slew < self.slew_l[x as usize] {
                        final_slew = self.slew_l[x as usize];
                    }
                    x -= 1;
                }
            }
            let mut postclip: f64 = ceiling / (1.0 + final_slew * 1.3986013);
            if input_sample_l > postclip {
                input_sample_l = postclip;
            }
            if input_sample_l < -postclip {
                input_sample_l = -postclip;
            }
            noise =
                1.0 - f64::from(self.noise.right) / crate::noise::UINT_MAX * (1.0 - noise_level);
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = noise_level * noise + input_sample_r * (1.0 - noise);
                } else {
                    self.last_sample_r = ceiling;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > noise_level {
                self.was_pos_clip_r = true;
                input_sample_r = noise_level * noise + self.last_sample_r * (1.0 - noise);
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -noise_level * noise + input_sample_r * (1.0 - noise);
                } else {
                    self.last_sample_r = -ceiling;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -noise_level {
                self.was_neg_clip_r = true;
                input_sample_r = -noise_level * noise + self.last_sample_r * (1.0 - noise);
            }
            self.slew_r[i32::wrapping_mul(spacing, 2) as usize] =
                f64::abs(self.last_sample_r - input_sample_r);
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x > 0 {
                    self.slew_r[(x - 1) as usize] = self.slew_r[x as usize];
                    x -= 1;
                }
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
            if self.was_pos_clip_r || self.was_neg_clip_r {
                {
                    let mut x: i32 = spacing;
                    while x > 0 {
                        self.last_sample_r += self.intermediate_r[x as usize];
                        x -= 1;
                    }
                }
                self.last_sample_r /= f64::from(spacing);
            }
            final_slew = 0.0;
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x >= 0 {
                    if final_slew < self.slew_r[x as usize] {
                        final_slew = self.slew_r[x as usize];
                    }
                    x -= 1;
                }
            }
            postclip = ceiling / (1.0 + final_slew * 1.3986013);
            if input_sample_r > postclip {
                input_sample_r = postclip;
            }
            if input_sample_r < -postclip {
                input_sample_r = -postclip;
            }
            match mode {
                1 => {}
                2 => {
                    input_sample_l /= match_val;
                    input_sample_r /= match_val;
                }
                3 => {
                    input_sample_l = (input_sample_l - overshoot_l) / input_gain;
                    input_sample_r = (input_sample_r - overshoot_r) / input_gain;
                }
                _ => {}
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            crate::noise::decorrelate(self.noise.left, &mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
