//! NodeDither · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Out", "In"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "NodeDither",
    "rsnode",
    &[
        Parameter::new("Node", 0.04)
            .curve(|x| f64::from((x as f32 * 100.0).floor()))
            .unit("samples"),
        Parameter::new("Phase", 0.0).menu(MODES),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    gcount: i32,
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
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 5000),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 5000),
            gcount: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_node, control_phase] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut offset_a: i32 = (f64::from(control_node * 100.0f32) * overallscale) as i32;
        offset_a = offset_a.clamp(1, 2440);
        let phase = MODES.index(control_phase);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut current_dither_l: f64;
        let mut current_dither_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= 8388608.0;
            input_sample_r *= 8388608.0;
            if self.gcount < 0 || self.gcount > 2450 {
                self.gcount = 2450;
            }
            current_dither_l = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            input_sample_l += current_dither_l;
            current_dither_r = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            input_sample_r += current_dither_r;
            if phase == 1 {
                input_sample_l -= 1.0;
                input_sample_l += self.d_l[(self.gcount + offset_a) as usize];
                input_sample_r -= 1.0;
                input_sample_r += self.d_r[(self.gcount + offset_a) as usize];
            } else {
                input_sample_l -= self.d_l[(self.gcount + offset_a) as usize];
                input_sample_r -= self.d_r[(self.gcount + offset_a) as usize];
            }
            input_sample_l = f64::floor(input_sample_l);
            input_sample_r = f64::floor(input_sample_r);
            self.d_l[(self.gcount + 2450) as usize] = {
                self.d_l[self.gcount as usize] = current_dither_l;
                self.d_l[self.gcount as usize]
            };
            self.d_r[(self.gcount + 2450) as usize] = {
                self.d_r[self.gcount as usize] = current_dither_r;
                self.d_r[self.gcount as usize]
            };
            self.gcount -= 1;
            input_sample_l /= 8388608.0;
            input_sample_r /= 8388608.0;
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
