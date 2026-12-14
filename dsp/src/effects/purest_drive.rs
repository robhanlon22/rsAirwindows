//! PurestDrive · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestDrive", "rspurd", &[Parameter::new("Drive", 0.0)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    previous_sample_l: f64,
    previous_sample_r: f64,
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
        let &[control_drive] = params;
        let intensity = f64::from(control_drive);
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut apply: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l = f64::sin(input_sample_l);
            apply = f64::abs(self.previous_sample_l + input_sample_l) / 2.0 * intensity;
            input_sample_l = dry_sample_l * (1.0 - apply) + input_sample_l * apply;
            self.previous_sample_l = f64::sin(dry_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            apply = f64::abs(self.previous_sample_r + input_sample_r) / 2.0 * intensity;
            input_sample_r = dry_sample_r * (1.0 - apply) + input_sample_r * apply;
            self.previous_sample_r = f64::sin(dry_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
