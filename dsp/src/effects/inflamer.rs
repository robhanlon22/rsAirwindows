//! Inflamer · Airwindows (MIT)
use crate::{bit_shift, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Inflamer",
    "rsinfl",
    &[
        Parameter::new("Drive", 0.5),
        Parameter::new("Curve", 0.5),
        Parameter::new("Effect", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_drive, control_curve, control_effect] = params;
        let gain = bit_shift::gain(bit_shift::volume_steps(control_drive) + 1);
        let [negacurve, curve] = bit_shift::pan(1, control_curve);
        let effect_out = f64::from(control_effect);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= gain;
            let mut inflamer_plus: f64 = input_sample_l * 2.0 - f64::powf(input_sample_l, 2.0);
            let mut inflamer_minus: f64 = input_sample_l + f64::powf(input_sample_l, 3.0) * 0.25
                - (f64::powf(input_sample_l, 2.0) + f64::powf(input_sample_l, 4.0)) * 0.0625;
            input_sample_l = inflamer_plus * curve + inflamer_minus * negacurve;
            input_sample_l = input_sample_l * effect_out + dry_sample_l * (1.0 - effect_out);
            input_sample_r *= gain;
            inflamer_plus = input_sample_r * 2.0 - f64::powf(input_sample_r, 2.0);
            inflamer_minus = input_sample_r + f64::powf(input_sample_r, 3.0) * 0.25
                - (f64::powf(input_sample_r, 2.0) + f64::powf(input_sample_r, 4.0)) * 0.0625;
            input_sample_r = inflamer_plus * curve + inflamer_minus * negacurve;
            input_sample_r = input_sample_r * effect_out + dry_sample_r * (1.0 - effect_out);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
