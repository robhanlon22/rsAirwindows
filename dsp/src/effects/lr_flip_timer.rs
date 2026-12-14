//! LRFlipTimer · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "LRFlipTimer",
    "rslrft",
    &[Parameter::new("Minutes", 0.0).linear(1.0, 10.0)],
);

#[derive(Debug, Default)]
struct State {
    tick: u32,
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
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_minutes = params[0];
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
                    if crossfade < 0.5 {
                        output_sample_l =
                            input_sample_l * crossfade + input_sample_r * (1.0 - crossfade);
                        output_sample_r =
                            input_sample_r * crossfade + input_sample_l * (1.0 - crossfade);
                    } else {
                        crossfade = f64::abs(crossfade - 1.0);
                        output_sample_l =
                            input_sample_r * crossfade + input_sample_l * (1.0 - crossfade);
                        output_sample_r =
                            input_sample_l * crossfade + input_sample_r * (1.0 - crossfade);
                    }
                } else {
                    output_sample_l = input_sample_l;
                    output_sample_r = input_sample_r;
                }
            } else if self.tick - time < transition {
                let mut crossfade: f64 = f64::from(self.tick - time);
                crossfade /= f64::from(transition);
                if crossfade < 0.5 {
                    output_sample_l =
                        input_sample_r * crossfade + input_sample_l * (1.0 - crossfade);
                    output_sample_r =
                        input_sample_l * crossfade + input_sample_r * (1.0 - crossfade);
                } else {
                    crossfade = f64::abs(crossfade - 1.0);
                    output_sample_l =
                        input_sample_l * crossfade + input_sample_r * (1.0 - crossfade);
                    output_sample_r =
                        input_sample_r * crossfade + input_sample_l * (1.0 - crossfade);
                }
            } else {
                output_sample_l = input_sample_r;
                output_sample_r = input_sample_l;
            }
            *left_sample = output_sample_l;
            *right_sample = output_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_minutes = params[0];
        let time: u32 = ((f64::from(control_minutes) * 9.0 + 1.0) * 60.0 * sample_rate) as u32;
        let transition: u32 = (sample_rate * 0.1) as u32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let input_sample_l: f32 = *left_sample as f32;
            let input_sample_r: f32 = *right_sample as f32;
            let output_sample_l: f32;
            let output_sample_r: f32;
            self.tick += 1;
            if self.tick > u32::wrapping_mul(time, 2_u32) {
                self.tick = 0_u32;
            }
            if self.tick < time {
                if self.tick < transition {
                    let mut crossfade: f64 = f64::from(self.tick);
                    crossfade /= f64::from(transition);
                    if crossfade < 0.5 {
                        output_sample_l = (f64::from(input_sample_l) * crossfade
                            + f64::from(input_sample_r) * (1.0 - crossfade))
                            as f32;
                        output_sample_r = (f64::from(input_sample_r) * crossfade
                            + f64::from(input_sample_l) * (1.0 - crossfade))
                            as f32;
                    } else {
                        crossfade = f64::abs(crossfade - 1.0);
                        output_sample_l = (f64::from(input_sample_r) * crossfade
                            + f64::from(input_sample_l) * (1.0 - crossfade))
                            as f32;
                        output_sample_r = (f64::from(input_sample_l) * crossfade
                            + f64::from(input_sample_r) * (1.0 - crossfade))
                            as f32;
                    }
                } else {
                    output_sample_l = input_sample_l;
                    output_sample_r = input_sample_r;
                }
            } else if self.tick - time < transition {
                let mut crossfade: f64 = f64::from(self.tick - time);
                crossfade /= f64::from(transition);
                if crossfade < 0.5 {
                    output_sample_l = (f64::from(input_sample_r) * crossfade
                        + f64::from(input_sample_l) * (1.0 - crossfade))
                        as f32;
                    output_sample_r = (f64::from(input_sample_l) * crossfade
                        + f64::from(input_sample_r) * (1.0 - crossfade))
                        as f32;
                } else {
                    crossfade = f64::abs(crossfade - 1.0);
                    output_sample_l = (f64::from(input_sample_l) * crossfade
                        + f64::from(input_sample_r) * (1.0 - crossfade))
                        as f32;
                    output_sample_r = (f64::from(input_sample_r) * crossfade
                        + f64::from(input_sample_l) * (1.0 - crossfade))
                        as f32;
                }
            } else {
                output_sample_l = input_sample_r;
                output_sample_r = input_sample_l;
            }
            *left_sample = f64::from(output_sample_l);
            *right_sample = f64::from(output_sample_r);
        }
    }
}
