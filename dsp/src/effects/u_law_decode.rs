//! uLawDecode · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "uLawDecode",
    "rsuldc",
    &[Parameter::new("Gain", 1.0), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_dry_wet] = params;
        let gain = f64::from(control_gain);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if gain != 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if input_sample_l > 0.0 {
                input_sample_l = (f64::powf(256.0, f64::abs(input_sample_l)) - 1.0) / 255.0;
            }
            if input_sample_l < 0.0 {
                input_sample_l = -(f64::powf(256.0, f64::abs(input_sample_l)) - 1.0) / 255.0;
            }
            if input_sample_r > 0.0 {
                input_sample_r = (f64::powf(256.0, f64::abs(input_sample_r)) - 1.0) / 255.0;
            }
            if input_sample_r < 0.0 {
                input_sample_r = -(f64::powf(256.0, f64::abs(input_sample_r)) - 1.0) / 255.0;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
