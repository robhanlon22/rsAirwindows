//! SurgeMono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "SurgeMono",
    "rssrgm",
    &[Parameter::new("Surge", 0.0), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug)]
struct State {
    fpd: u32,
    chase_a: f64,
    chase_b: f64,
    chase_c: f64,
    chase_d: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            fpd: 123456789,
            chase_a: 0.0,
            chase_b: 0.0,
            chase_c: 0.0,
            chase_d: 0.0,
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_surge, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut input_sample: f64;
        let mut dry_sample: f64;
        let mut chase_max: f64 = 0.0;
        let intensity: f64 = (1.0 - f64::powf(1.0 - f64::from(control_surge), 2.0)) * 0.7;
        let attack: f64 = (intensity + 0.1) * 0.0005 / overallscale;
        let decay: f64 = (intensity + 0.001) * 5e-05 / overallscale;
        let wet = f64::from(control_dry_wet);
        let mut input_sense: f64;
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            input_sample = crate::noise::denormal(*left_sample, self.fpd);
            dry_sample = input_sample;
            input_sample *= 8.0;
            input_sample *= intensity;
            input_sense = f64::abs(input_sample);
            if chase_max < input_sense {
                self.chase_a += attack;
            }
            if chase_max > input_sense {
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
            if self.chase_c > decay {
                self.chase_c = decay;
            }
            if self.chase_c < -attack {
                self.chase_c = -attack;
            }
            self.chase_d += self.chase_c / overallscale;
            self.chase_d = self.chase_d.clamp(0.0, 1.0);
            chase_max = self.chase_a;
            if chase_max < self.chase_b {
                chase_max = self.chase_b;
            }
            if chase_max < self.chase_c {
                chase_max = self.chase_c;
            }
            if chase_max < self.chase_d {
                chase_max = self.chase_d;
            }
            input_sample *= chase_max;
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
