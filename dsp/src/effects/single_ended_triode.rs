//! SingleEndedTriode · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SingleEndedTriode",
    "rssetr",
    &[
        Parameter::new("Triode", 0.0),
        Parameter::new("Clas AB", 0.0),
        Parameter::new("Clas B", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    postsine: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            postsine: 0.0,
        };
        state.postsine = f64::sin(0.5);
        state
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_triode, control_clas_ab, control_clas_b, control_dry_wet] = params;
        let mut intensity = f64::powf(f64::from(control_triode), 2.0) * 8.0;
        let triode: f64 = intensity;
        intensity += 0.001;
        let softcrossover = f64::powf(f64::from(control_clas_ab), 3.0) / 8.0;
        let hardcrossover = f64::powf(f64::from(control_clas_b), 7.0) / 8.0;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if triode > 0.0 {
                input_sample_l *= intensity;
                input_sample_r *= intensity;
                input_sample_l -= 0.5;
                input_sample_r -= 0.5;
                let mut bridgerectifier = f64::abs(input_sample_l);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_l > 0.0 {
                    input_sample_l = bridgerectifier;
                } else {
                    input_sample_l = -bridgerectifier;
                }
                bridgerectifier = f64::abs(input_sample_r);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if input_sample_r > 0.0 {
                    input_sample_r = bridgerectifier;
                } else {
                    input_sample_r = -bridgerectifier;
                }
                input_sample_l += self.postsine;
                input_sample_r += self.postsine;
                input_sample_l /= intensity;
                input_sample_r /= intensity;
            }
            if softcrossover > 0.0 {
                let mut bridgerectifier = f64::abs(input_sample_l);
                if bridgerectifier > 0.0 {
                    bridgerectifier -=
                        softcrossover * (bridgerectifier + f64::sqrt(bridgerectifier));
                }
                if bridgerectifier < 0.0 {
                    bridgerectifier = 0.0;
                }
                if input_sample_l > 0.0 {
                    input_sample_l = bridgerectifier;
                } else {
                    input_sample_l = -bridgerectifier;
                }
                bridgerectifier = f64::abs(input_sample_r);
                if bridgerectifier > 0.0 {
                    bridgerectifier -=
                        softcrossover * (bridgerectifier + f64::sqrt(bridgerectifier));
                }
                if bridgerectifier < 0.0 {
                    bridgerectifier = 0.0;
                }
                if input_sample_r > 0.0 {
                    input_sample_r = bridgerectifier;
                } else {
                    input_sample_r = -bridgerectifier;
                }
            }
            if hardcrossover > 0.0 {
                let mut bridgerectifier = f64::abs(input_sample_l);
                bridgerectifier -= hardcrossover;
                if bridgerectifier < 0.0 {
                    bridgerectifier = 0.0;
                }
                if input_sample_l > 0.0 {
                    input_sample_l = bridgerectifier;
                } else {
                    input_sample_l = -bridgerectifier;
                }
                bridgerectifier = f64::abs(input_sample_r);
                bridgerectifier -= hardcrossover;
                if bridgerectifier < 0.0 {
                    bridgerectifier = 0.0;
                }
                if input_sample_r > 0.0 {
                    input_sample_r = bridgerectifier;
                } else {
                    input_sample_r = -bridgerectifier;
                }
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
