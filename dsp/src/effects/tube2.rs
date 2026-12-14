//! Tube2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Tube2",
    "rstubf",
    &[Parameter::new("Input", 0.5), Parameter::new("Tube", 0.5)],
);

#[derive(Debug, Default)]
struct State {
    previous_sample_a: f64,
    previous_sample_b: f64,
    previous_sample_c: f64,
    previous_sample_d: f64,
    previous_sample_e: f64,
    previous_sample_f: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_tube] = params;
        let overallscale = crate::math::scale(sample_rate);
        let input_pad = f64::from(control_input);
        let iterations: f64 = 1.0 - f64::from(control_tube);
        let powerfactor: i32 = (9.0 * iterations + 1.0) as i32;
        let asym_pad: f64 = f64::from(powerfactor);
        let gainscaling: f64 = 1.0 / f64::from(powerfactor + 1);
        let outputscaling: f64 = 1.0 + 1.0 / f64::from(powerfactor);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if input_pad < 1.0 {
                input_sample_l *= input_pad;
                input_sample_r *= input_pad;
            }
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
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l /= asym_pad;
            let mut sharpen: f64 = -input_sample_l;
            if sharpen > 0.0 {
                sharpen = 1.0 + f64::sqrt(sharpen);
            } else {
                sharpen = 1.0 - f64::sqrt(-sharpen);
            }
            input_sample_l -= input_sample_l * f64::abs(input_sample_l) * sharpen * 0.25;
            input_sample_l *= asym_pad;
            input_sample_r /= asym_pad;
            sharpen = -input_sample_r;
            if sharpen > 0.0 {
                sharpen = 1.0 + f64::sqrt(sharpen);
            } else {
                sharpen = 1.0 - f64::sqrt(-sharpen);
            }
            input_sample_r -= input_sample_r * f64::abs(input_sample_r) * sharpen * 0.25;
            input_sample_r *= asym_pad;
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
            let mut slew: f64 = self.previous_sample_e - input_sample_l;
            if overallscale > 1.9 {
                let stored: f64 = input_sample_l;
                input_sample_l += self.previous_sample_e;
                self.previous_sample_e = stored;
                input_sample_l *= 0.5;
            } else {
                self.previous_sample_e = input_sample_l;
            }
            if slew > 0.0 {
                slew = 1.0 + f64::sqrt(slew) * 0.5;
            } else {
                slew = 1.0 - f64::sqrt(-slew) * 0.5;
            }
            input_sample_l -= input_sample_l * f64::abs(input_sample_l) * slew * gainscaling;
            input_sample_l = input_sample_l.clamp(-0.52, 0.52);
            input_sample_l *= 1.923076923076923;
            slew = self.previous_sample_f - input_sample_r;
            if overallscale > 1.9 {
                let stored: f64 = input_sample_r;
                input_sample_r += self.previous_sample_f;
                self.previous_sample_f = stored;
                input_sample_r *= 0.5;
            } else {
                self.previous_sample_f = input_sample_r;
            }
            if slew > 0.0 {
                slew = 1.0 + f64::sqrt(slew) * 0.5;
            } else {
                slew = 1.0 - f64::sqrt(-slew) * 0.5;
            }
            input_sample_r -= input_sample_r * f64::abs(input_sample_r) * slew * gainscaling;
            input_sample_r = input_sample_r.clamp(-0.52, 0.52);
            input_sample_r *= 1.923076923076923;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
