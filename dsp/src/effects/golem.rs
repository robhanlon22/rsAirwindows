//! Golem · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["In/Mic", "Out/Mic", "In/DI", "Out/DI", "DefTime", "DefGain"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Golem",
    "rsgolm",
    &[
        Parameter::new("Balance", 0.5).linear(-1.0, 1.0),
        Parameter::new("Offset", 0.5).linear(-1.0, 1.0),
        Parameter::new("Phase", 0.0).menu(MODES),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    flip: bool,
    p: Box<[f64]>,
    count: i32,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(old: Option<&mut Self>) -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            flip: false,
            p: crate::buffer(old.map(|s| &mut s.p), 0.0, 4099),
            count: 0,
        };
        {
            state.count = 0;
            while state.count < 4098 {
                state.p[state.count as usize] = 0.0;
                state.count += 1;
            }
        }
        state.flip = true;
        state
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_balance, control_offset, control_phase] = params;
        let phase = MODES.index(control_phase) + 1;
        let balance = (f64::from(control_balance) * 2.0 - 1.0) / 2.0;
        let mut gain_l: f64 = 0.5 - balance;
        let mut gain_r: f64 = 0.5 + balance;
        let mut range: f64 = 30.0;
        if phase == 3 {
            range = 700.0;
        }
        if phase == 4 {
            range = 700.0;
        }
        let mut offset = f64::powf(f64::from(control_offset) * 2.0 - 1.0, 5.0) * range;
        if phase > 4 {
            offset = 0.0;
        }
        if phase > 5 {
            gain_l = 0.5;
            gain_r = 0.5;
        }
        let near: i32 = f64::floor(f64::abs(offset)) as i32;
        let far_level = f64::abs(offset) - f64::from(near);
        let far: i32 = near + 1;
        let near_level: f64 = 1.0 - far_level;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if phase == 2 {
                input_sample_l = -input_sample_l;
            }
            if phase == 4 {
                input_sample_l = -input_sample_l;
            }
            input_sample_l *= gain_l;
            input_sample_r *= gain_r;
            if self.count < 1 || self.count > 2048 {
                self.count = 2048;
            }
            if offset > 0.0 {
                self.p[(self.count + 2048) as usize] = {
                    self.p[self.count as usize] = input_sample_l;
                    self.p[self.count as usize]
                };
                input_sample_l = self.p[(self.count + near) as usize] * near_level;
                input_sample_l += self.p[(self.count + far) as usize] * far_level;
            }
            if offset < 0.0 {
                self.p[(self.count + 2048) as usize] = {
                    self.p[self.count as usize] = input_sample_r;
                    self.p[self.count as usize]
                };
                input_sample_r = self.p[(self.count + near) as usize] * near_level;
                input_sample_r += self.p[(self.count + far) as usize] * far_level;
            }
            self.count = i32::wrapping_sub(self.count, 1);
            input_sample_l += input_sample_r;
            input_sample_r = input_sample_l;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
