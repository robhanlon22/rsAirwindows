//! PurestWarm · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Normal", "Inverse"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestWarm",
    "rspuwm",
    &[Parameter::new("Polarity", 0.0).menu(MODES)],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_polarity] = params;
        let polarity = MODES.index(control_polarity);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if polarity == 1 {
                if input_sample_l < 0.0 {
                    input_sample_l = -(f64::sin(-input_sample_l * 1.57079634) / 1.57079634);
                    crate::noise::xorshift(&mut self.noise.left);
                    crate::noise::xorshift(&mut self.noise.right);
                    if precision.is_single() {
                        crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                        crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
                    }
                }
                if input_sample_r < 0.0 {
                    input_sample_r = -(f64::sin(-input_sample_r * 1.57079634) / 1.57079634);
                    crate::noise::xorshift(&mut self.noise.left);
                    crate::noise::xorshift(&mut self.noise.right);
                    if precision.is_single() {
                        crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                        crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
                    }
                }
            } else {
                if input_sample_l > 0.0 {
                    input_sample_l = f64::sin(input_sample_l * 1.57079634) / 1.57079634;
                    crate::noise::xorshift(&mut self.noise.left);
                    crate::noise::xorshift(&mut self.noise.right);
                    if precision.is_single() {
                        crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                        crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
                    }
                }
                if input_sample_r > 0.0 {
                    input_sample_r = f64::sin(input_sample_r * 1.57079634) / 1.57079634;
                    crate::noise::xorshift(&mut self.noise.left);
                    crate::noise::xorshift(&mut self.noise.right);
                    if precision.is_single() {
                        crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                        crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
                    }
                }
            }
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
