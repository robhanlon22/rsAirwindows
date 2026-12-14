//! SoftGate · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SoftGate",
    "rslisg",
    &[
        Parameter::new("Thresh", 0.5),
        Parameter::new("Darken", 0.5),
        Parameter::new("Silence", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    stored_l: [f64; 2],
    diff_l: f64,
    stored_r: [f64; 2],
    diff_r: f64,
    gate: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            stored_l: [0.0; 2],
            diff_l: 0.0,
            stored_r: [0.0; 2],
            diff_r: 0.0,
            gate: 1.1,
        };
        state.stored_l[0] = {
            state.stored_l[1] = 0.0;
            state.stored_l[1]
        };
        state.stored_r[0] = {
            state.stored_r[1] = 0.0;
            state.stored_r[1]
        };
        state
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
        let &[control_thresh, control_darken, control_silence] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold = f64::powf(f64::from(control_thresh), 6.0);
        let mut recovery = f64::powf(f64::from(control_darken) * 0.5, 6.0);
        recovery /= overallscale;
        let baseline = f64::powf(f64::from(control_silence), 6.0);
        let invrec: f64 = 1.0 - recovery;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.stored_l[1] = self.stored_l[0];
            self.stored_l[0] = input_sample_l;
            self.diff_l = self.stored_l[0] - self.stored_l[1];
            self.stored_r[1] = self.stored_r[0];
            self.stored_r[0] = input_sample_r;
            self.diff_r = self.stored_r[0] - self.stored_r[1];
            if self.gate > 0.0 {
                self.gate = (self.gate - baseline) * invrec + baseline;
            }
            if f64::abs(self.diff_r) > threshold || f64::abs(self.diff_l) > threshold {
                self.gate = 1.1;
            } else {
                self.gate *= invrec;
                if threshold > 0.0 {
                    self.gate += f64::abs(input_sample_l) / threshold * recovery;
                    self.gate += f64::abs(input_sample_r) / threshold * recovery;
                }
            }
            if self.gate < 0.0 {
                self.gate = 0.0;
            }
            if self.gate < 1.0 {
                self.stored_l[0] = self.stored_l[1] + self.diff_l * self.gate;
                self.stored_r[0] = self.stored_r[1] + self.diff_r * self.gate;
            }
            if self.gate < 1.0 {
                input_sample_l = input_sample_l * self.gate + self.stored_l[0] * (1.0 - self.gate);
                input_sample_r = input_sample_r * self.gate + self.stored_r[0] * (1.0 - self.gate);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
