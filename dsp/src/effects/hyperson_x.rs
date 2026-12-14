//! HypersonX · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&[
    "Reso A", "Reso B", "Reso C", "Reso D", "Reso E", "Reso F", "Reso G",
]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "HypersonX",
    "rshypx",
    &[Parameter::new("Q", 0.5).menu(MODES)],
);

#[derive(Debug, Default)]
struct State {
    fix_a: crate::biquad::Stereo,
    noise: crate::noise::Stereo,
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
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_q = params[0];
        let mut cutoff: f64 = 25000.0 / sample_rate;
        if cutoff > 0.49 {
            cutoff = 0.49;
        }
        self.fix_a.freq = cutoff;
        match MODES.index(control_q) {
            0 => {
                self.fix_a.reso = 4.46570214;
            }
            1 => {
                self.fix_a.reso = 1.51387132;
            }
            2 => {
                self.fix_a.reso = 0.93979296;
            }
            3 => {
                self.fix_a.reso = 0.70710678;
            }
            4 => {
                self.fix_a.reso = 0.59051105;
            }
            5 => {
                self.fix_a.reso = 0.52972649;
            }
            6 => {
                self.fix_a.reso = 0.50316379;
            }
            _ => {}
        }
        self.fix_a.tune_lowpass();
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut out_sample: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_q = params[0];
        let mut cutoff: f64 = 25000.0 / sample_rate;
        if cutoff > 0.49 {
            cutoff = 0.49;
        }
        self.fix_a.freq = cutoff;
        match MODES.index(control_q) {
            0 => {
                self.fix_a.reso = 4.46570214;
            }
            1 => {
                self.fix_a.reso = 1.51387132;
            }
            2 => {
                self.fix_a.reso = 0.93979296;
            }
            3 => {
                self.fix_a.reso = 0.70710678;
            }
            4 => {
                self.fix_a.reso = 0.59051105;
            }
            5 => {
                self.fix_a.reso = 0.52972649;
            }
            6 => {
                self.fix_a.reso = 0.50316379;
            }
            _ => {}
        }
        self.fix_a.tune_lowpass();
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut out_sample: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            expon = crate::noise::exponent(f64::from(input_sample_r as f32));
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
