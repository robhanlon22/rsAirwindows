//! Mojo · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mojo",
    "rsmojo",
    &[Parameter::new("Input", 0.5).linear(-12.0, 12.0).unit("dB")],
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
        let &[control_input] = params;
        let gain = f64::powf(10.0, (f64::from(control_input) * 24.0 - 12.0) / 20.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if gain != 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            let mut mojo = f64::powf(f64::abs(input_sample_l), 0.25);
            if mojo > 0.0 {
                input_sample_l = f64::sin(input_sample_l * mojo * std::f64::consts::PI * 0.5)
                    / mojo
                    * 0.987654321;
            }
            mojo = f64::powf(f64::abs(input_sample_r), 0.25);
            if mojo > 0.0 {
                input_sample_r = f64::sin(input_sample_r * mojo * std::f64::consts::PI * 0.5)
                    / mojo
                    * 0.987654321;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
