//! Silhouette · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Silhouette", "rssilh", &[Parameter::new("Dry/Wet", 0.0)]);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    out_sample_l: f64,
    last_sample_r: f64,
    out_sample_r: f64,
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
        let &[control_dry_wet] = params;
        let wet = f64::powf(f64::from(control_dry_wet), 5.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = bridgerectifier;
            } else {
                input_sample_l = -bridgerectifier;
            }
            let mut silhouette: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            silhouette -= 0.5;
            silhouette *= 2.0;
            silhouette *= f64::abs(input_sample_l);
            crate::noise::xorshift(&mut self.noise.left);
            let mut smoother: f64 = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            smoother -= 0.5;
            smoother *= 2.0;
            smoother *= f64::abs(self.last_sample_l);
            self.last_sample_l = input_sample_l;
            silhouette += smoother;
            bridgerectifier = f64::abs(silhouette) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if silhouette > 0.0 {
                silhouette = bridgerectifier;
            } else {
                silhouette = -bridgerectifier;
            }
            input_sample_l = (silhouette + self.out_sample_l) / 2.0;
            self.out_sample_l = silhouette;
            bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = 1.0 - f64::cos(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = bridgerectifier;
            } else {
                input_sample_r = -bridgerectifier;
            }
            silhouette = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            silhouette -= 0.5;
            silhouette *= 2.0;
            silhouette *= f64::abs(input_sample_r);
            crate::noise::xorshift(&mut self.noise.right);
            smoother = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            smoother -= 0.5;
            smoother *= 2.0;
            smoother *= f64::abs(self.last_sample_r);
            self.last_sample_r = input_sample_r;
            silhouette += smoother;
            bridgerectifier = f64::abs(silhouette) * 1.57079633;
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.57079633;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if silhouette > 0.0 {
                silhouette = bridgerectifier;
            } else {
                silhouette = -bridgerectifier;
            }
            input_sample_r = (silhouette + self.out_sample_r) / 2.0;
            self.out_sample_r = silhouette;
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
