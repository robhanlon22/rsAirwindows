//! UltrasonX · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Reso A", "Reso B", "Reso C", "Reso D", "Reso E"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "UltrasonX",
    "rsultx",
    &[Parameter::new("Q", 0.5).menu(MODES)],
);

#[derive(Debug)]
struct State {
    fix_a: crate::biquad::Stereo,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            fix_a: Default::default(),
            noise: crate::noise::Stereo::default(),
        };
        state.fix_a.reso = 0.7071;
        state
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_q] = params;
        self.fix_a.freq = 21000.0 / sample_rate;
        match MODES.index(control_q) {
            0 => {
                self.fix_a.reso = 3.19622661;
            }
            1 => {
                self.fix_a.reso = 1.10134463;
            }
            2 => {
                self.fix_a.reso = 0.70710678;
            }
            3 => {
                self.fix_a.reso = 0.56116312;
            }
            4 => {
                self.fix_a.reso = 0.50623256;
            }
            _ => {}
        }
        self.fix_a.tune_lowpass();
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut temp: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = temp;
            temp = self.fix_a.right(input_sample_r);
            input_sample_r = temp;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
