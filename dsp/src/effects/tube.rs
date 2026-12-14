//! Tube · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Tube", "rstube", &[Parameter::new("TUBE", 0.0)]);

#[derive(Debug, Default)]
struct State {
    previous_sample_a: f64,
    previous_sample_b: f64,
    previous_sample_c: f64,
    previous_sample_d: f64,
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
        let &[control_tube] = params;
        let overallscale = crate::math::scale(sample_rate);
        let gain: f64 = 1.0 + f64::from(control_tube) * 0.2246161992650486;
        let iterations: f64 = 1.0 - f64::from(control_tube);
        let powerfactor: i32 = (5.0 * iterations + 1.0) as i32;
        let gainscaling: f64 = 1.0 / f64::from(powerfactor + 1);
        let outputscaling: f64 = 1.0 + 1.0 / f64::from(powerfactor);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if overallscale > 1.9 {
                let mut stored: f64 = input_sample_l;
                input_sample_l += self.previous_sample_a;
                self.previous_sample_a = stored;
                input_sample_l *= 0.5;
                stored = input_sample_r;
                input_sample_r += self.previous_sample_b;
                self.previous_sample_b = stored;
                input_sample_r *= 0.5;
            }
            input_sample_l *= gain;
            input_sample_r *= gain;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            let mut factor: f64 = input_sample_l;
            {
                let mut x: i32 = 0;
                while x < powerfactor {
                    factor *= input_sample_l;
                    x += 1;
                }
            }
            if powerfactor % 2 == 1 && input_sample_l != 0.0 {
                factor = factor / input_sample_l * f64::abs(input_sample_l);
            }
            factor *= gainscaling;
            input_sample_l -= factor;
            input_sample_l *= outputscaling;
            factor = input_sample_r;
            {
                let mut x: i32 = 0;
                while x < powerfactor {
                    factor *= input_sample_r;
                    x += 1;
                }
            }
            if powerfactor % 2 == 1 && input_sample_r != 0.0 {
                factor = factor / input_sample_r * f64::abs(input_sample_r);
            }
            factor *= gainscaling;
            input_sample_r -= factor;
            input_sample_r *= outputscaling;
            if overallscale > 1.9 {
                let mut stored: f64 = input_sample_l;
                input_sample_l += self.previous_sample_c;
                self.previous_sample_c = stored;
                input_sample_l *= 0.5;
                stored = input_sample_r;
                input_sample_r += self.previous_sample_d;
                self.previous_sample_d = stored;
                input_sample_r *= 0.5;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
