//! Flipity · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&[
    "Dry", "Flip L", "Flip R", "Flip LR", "Swap LR", "Swip L", "Swip R", "Swip LR",
]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Flipity",
    "rsfpty",
    &[Parameter::new("Flipity", 0.0).menu(MODES)],
);

#[derive(Debug, Default)]
struct State;

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_flipity] = params;
        let flipity = MODES.index(control_flipity);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            let temp: f64;
            match flipity {
                0 => {}
                1 => {
                    input_sample_l = -input_sample_l;
                }
                2 => {
                    input_sample_r = -input_sample_r;
                }
                3 => {
                    input_sample_l = -input_sample_l;
                    input_sample_r = -input_sample_r;
                }
                4 => {
                    temp = input_sample_l;
                    input_sample_l = input_sample_r;
                    input_sample_r = temp;
                }
                5 => {
                    temp = input_sample_l;
                    input_sample_l = -input_sample_r;
                    input_sample_r = temp;
                }
                6 => {
                    temp = input_sample_l;
                    input_sample_l = input_sample_r;
                    input_sample_r = -temp;
                }
                7 => {
                    temp = input_sample_l;
                    input_sample_l = -input_sample_r;
                    input_sample_r = -temp;
                }
                _ => {}
            }
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
