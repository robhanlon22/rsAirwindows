//! MSFlipTimer · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MSFlipTimer",
    "rsmsft",
    &[Parameter::new("Minutes", 0.0).linear(1.0, 10.0)],
);

#[derive(Debug, Default)]
struct State {
    tick: u32,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_minutes] = params;
        let time: u32 = ((f64::from(control_minutes) * 9.0 + 1.0) * 60.0 * sample_rate) as u32;
        let transition: u32 = (sample_rate * 0.1) as u32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let input_sample_l: f64 = *left_sample;
            let input_sample_r: f64 = *right_sample;
            let output_sample_l: f64;
            let output_sample_r: f64;
            self.tick += 1;
            if self.tick > u32::wrapping_mul(time, 2_u32) {
                self.tick = 0_u32;
            }
            if self.tick < time {
                if self.tick < transition {
                    let mut crossfade: f64 = f64::from(self.tick);
                    crossfade /= f64::from(transition);
                    let mono: f64 = (input_sample_l + input_sample_r) * 0.5;
                    if crossfade < 0.5 {
                        output_sample_l = input_sample_l * crossfade + mono * (1.0 - crossfade);
                        output_sample_r = input_sample_r * crossfade + mono * (1.0 - crossfade);
                    } else {
                        crossfade = f64::abs(crossfade - 1.0);
                        output_sample_l = mono * crossfade + input_sample_l * (1.0 - crossfade);
                        output_sample_r = mono * crossfade + input_sample_r * (1.0 - crossfade);
                    }
                } else {
                    output_sample_l = input_sample_l;
                    output_sample_r = input_sample_r;
                }
            } else if self.tick - time < transition {
                let mut crossfade: f64 = f64::from(self.tick - time);
                crossfade /= f64::from(transition);
                let mono: f64 = (input_sample_l + input_sample_r) * 0.5;
                if crossfade < 0.5 {
                    output_sample_l = mono * crossfade + input_sample_l * (1.0 - crossfade);
                    output_sample_r = mono * crossfade + input_sample_r * (1.0 - crossfade);
                } else {
                    crossfade = f64::abs(crossfade - 1.0);
                    output_sample_l = input_sample_l * crossfade + mono * (1.0 - crossfade);
                    output_sample_r = input_sample_r * crossfade + mono * (1.0 - crossfade);
                }
            } else {
                let mono: f64 = (input_sample_l + input_sample_r) * 0.5;
                output_sample_l = {
                    output_sample_r = mono;
                    output_sample_r
                };
            }
            *left_sample = output_sample_l;
            *right_sample = output_sample_r;
        }
    }
}
