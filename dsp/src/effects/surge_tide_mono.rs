//! SurgeTideMono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "SurgeTideMono",
    "rssurm",
    &[
        Parameter::new("Surge Node", 0.5),
        Parameter::new("Surge Rate", 0.3),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    fpd: u32,
    chase_a: f64,
    chase_b: f64,
    chase_c: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            fpd: 123456789,
            chase_a: 0.0,
            chase_b: 0.0,
            chase_c: 0.0,
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_surge_node, control_surge_rate, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut input_sample: f64;
        let mut dry_sample: f64;
        let intensity = f64::from(control_surge_node);
        let attack = (f64::from(control_surge_rate) + 0.1) * 0.0005 / overallscale;
        let decay = (f64::from(control_surge_rate) + 0.001) * 5e-05 / overallscale;
        let wet = f64::from(control_dry_wet);
        let mut input_sense: f64;
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            input_sample = crate::noise::denormal(*left_sample, self.fpd);
            dry_sample = input_sample;
            input_sample *= 8.0;
            input_sample *= intensity;
            input_sense = f64::abs(input_sample);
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
            input_sample *= self.chase_c;
            input_sample = dry_sample - input_sample * intensity;
            input_sample = dry_sample * (1.0 - wet) + input_sample * wet;

            let expon: i32 = crate::noise::exponent(f64::from(input_sample as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample += (f64::from(self.fpd) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample;
        }
    }
}
