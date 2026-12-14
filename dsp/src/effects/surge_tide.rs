//! SurgeTide · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SurgeTide",
    "rssurg",
    &[
        Parameter::new("SurgeNode", 0.5),
        Parameter::new("SurgeRate", 0.3),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    chase_a: f64,
    chase_b: f64,
    chase_c: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            chase_a: 0.0,
            chase_b: 0.0,
            chase_c: 0.0,
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_surge_node, control_surge_rate, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let intensity = f64::from(control_surge_node);
        let attack = (f64::from(control_surge_rate) + 0.1) * 0.0005 / overallscale;
        let decay = (f64::from(control_surge_rate) + 0.001) * 5e-05 / overallscale;
        let wet = f64::from(control_dry_wet);
        let mut input_sense: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l *= 8.0;
            input_sample_r *= 8.0;
            input_sample_l *= intensity;
            input_sample_r *= intensity;
            input_sense = f64::abs(input_sample_l);
            if f64::abs(input_sample_r) > input_sense {
                input_sense = f64::abs(input_sample_r);
            }
            if self.chase_c < input_sense {
                self.chase_a += attack;
            }
            if self.chase_c > input_sense {
                self.chase_a -= decay;
            }
            if self.chase_a > decay {
                self.chase_a = decay;
            }
            if self.chase_a < -attack {
                self.chase_a = -attack;
            }
            self.chase_b += self.chase_a / overallscale;
            if self.chase_b > decay {
                self.chase_b = decay;
            }
            if self.chase_b < -attack {
                self.chase_b = -attack;
            }
            self.chase_c += self.chase_b / overallscale;
            self.chase_c = self.chase_c.clamp(0.0, 1.0);
            input_sample_l *= self.chase_c;
            input_sample_l = dry_sample_l - input_sample_l * intensity;
            input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * wet;
            input_sample_r *= self.chase_c;
            input_sample_r = dry_sample_r - input_sample_r * intensity;
            input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
