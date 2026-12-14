//! SoftGateMono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "SoftGateMono",
    "rslisf",
    &[
        Parameter::new("Bright Threshold", 0.5),
        Parameter::new("Darken Speed", 0.5),
        Parameter::new("Base Silence", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    stored_l: [f64; 2],
    diff_l: f64,
    gate: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            stored_l: [0.0; 2],
            diff_l: 0.0,
            gate: 1.1,
            fpd: 123456789,
        };
        state.stored_l[0] = {
            state.stored_l[1] = 0.0;
            state.stored_l[1]
        };
        state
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
        let &[control_bright_threshold, control_darken_speed, control_base_silence] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold = f64::powf(f64::from(control_bright_threshold), 6.0);
        let mut recovery = f64::powf(f64::from(control_darken_speed) * 0.5, 6.0);
        recovery /= overallscale;
        let baseline = f64::powf(f64::from(control_base_silence), 6.0);
        let invrec: f64 = 1.0 - recovery;
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample: f64 = crate::noise::denormal(*left_sample, self.fpd);
            self.stored_l[1] = self.stored_l[0];
            self.stored_l[0] = input_sample;
            self.diff_l = self.stored_l[0] - self.stored_l[1];
            if self.gate > 0.0 {
                self.gate = (self.gate - baseline) * invrec + baseline;
            }
            if f64::abs(self.diff_l) > threshold {
                self.gate = 1.1;
            } else {
                self.gate *= invrec;
                if threshold > 0.0 {
                    self.gate += f64::abs(input_sample) / threshold * recovery;
                }
            }
            if self.gate < 0.0 {
                self.gate = 0.0;
            }
            if self.gate < 1.0 {
                self.stored_l[0] = self.stored_l[1] + self.diff_l * self.gate;
            }
            if self.gate < 1.0 {
                input_sample = input_sample * self.gate + self.stored_l[0] * (1.0 - self.gate);
            }

            let expon: i32 = crate::noise::exponent(f64::from(input_sample as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample += (f64::from(self.fpd) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample;
        }
    }
}
