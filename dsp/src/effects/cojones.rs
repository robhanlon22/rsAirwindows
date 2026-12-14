//! Cojones · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Cojones",
    "rsCojo",
    &[
        Parameter::new("Breathy", 0.5).linear(0.0, 2.0),
        Parameter::new("Cojones", 0.5).linear(0.0, 2.0),
        Parameter::new("Body", 0.5).linear(0.0, 2.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    stored_l: [f64; 2],
    diff_l: [f64; 6],
    stored_r: [f64; 2],
    diff_r: [f64; 6],
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            stored_l: [0.0; 2],
            diff_l: [0.0; 6],
            stored_r: [0.0; 2],
            diff_r: [0.0; 6],
        };
        state.stored_l[0] = {
            state.stored_l[1] = 0.0;
            state.stored_l[1]
        };
        state.diff_l[0] = {
            state.diff_l[1] = {
                state.diff_l[2] = {
                    state.diff_l[3] = {
                        state.diff_l[4] = {
                            state.diff_l[5] = 0.0;
                            state.diff_l[5]
                        };
                        state.diff_l[4]
                    };
                    state.diff_l[3]
                };
                state.diff_l[2]
            };
            state.diff_l[1]
        };
        state.stored_r[0] = {
            state.stored_r[1] = 0.0;
            state.stored_r[1]
        };
        state.diff_r[0] = {
            state.diff_r[1] = {
                state.diff_r[2] = {
                    state.diff_r[3] = {
                        state.diff_r[4] = {
                            state.diff_r[5] = 0.0;
                            state.diff_r[5]
                        };
                        state.diff_r[4]
                    };
                    state.diff_r[3]
                };
                state.diff_r[2]
            };
            state.diff_r[1]
        };
        state
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_breathy, control_cojones, control_body, control_output, control_dry_wet] =
            params;
        let breathy = f64::from(control_breathy) * 2.0;
        let cojones = f64::from(control_cojones) * 2.0;
        let body = f64::from(control_body) * 2.0;
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        let mut average_l: [f64; 5] = [0.0; 5];
        let mut average_r: [f64; 5] = [0.0; 5];
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.stored_l[1] = self.stored_l[0];
            self.stored_l[0] = input_sample_l;
            self.diff_l[5] = self.diff_l[4];
            self.diff_l[4] = self.diff_l[3];
            self.diff_l[3] = self.diff_l[2];
            self.diff_l[2] = self.diff_l[1];
            self.diff_l[1] = self.diff_l[0];
            self.diff_l[0] = self.stored_l[0] - self.stored_l[1];
            average_l[0] = self.diff_l[0] + self.diff_l[1];
            average_l[1] = average_l[0] + self.diff_l[2];
            average_l[2] = average_l[1] + self.diff_l[3];
            average_l[3] = average_l[2] + self.diff_l[4];
            average_l[4] = average_l[3] + self.diff_l[5];
            average_l[0] /= 2.0;
            average_l[1] /= 3.0;
            average_l[2] /= 4.0;
            average_l[3] /= 5.0;
            average_l[4] /= 6.0;
            let mut mean_a: f64 = self.diff_l[0];
            let mut mean_b: f64 = self.diff_l[0];
            if f64::abs(average_l[4]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_l[4];
            }
            if f64::abs(average_l[3]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_l[3];
            }
            if f64::abs(average_l[2]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_l[2];
            }
            if f64::abs(average_l[1]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_l[1];
            }
            if f64::abs(average_l[0]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_l[0];
            }
            let mut mean_out: f64 = (mean_a + mean_b) / 2.0;
            self.stored_l[0] = self.stored_l[1] + mean_out;
            let mut output_sample: f64 = self.stored_l[0] * body;
            output_sample += (input_sample_l - self.stored_l[0] - average_l[1]) * cojones;
            output_sample += average_l[1] * breathy;
            input_sample_l = output_sample;
            self.stored_r[1] = self.stored_r[0];
            self.stored_r[0] = input_sample_r;
            self.diff_r[5] = self.diff_r[4];
            self.diff_r[4] = self.diff_r[3];
            self.diff_r[3] = self.diff_r[2];
            self.diff_r[2] = self.diff_r[1];
            self.diff_r[1] = self.diff_r[0];
            self.diff_r[0] = self.stored_r[0] - self.stored_r[1];
            average_r[0] = self.diff_r[0] + self.diff_r[1];
            average_r[1] = average_r[0] + self.diff_r[2];
            average_r[2] = average_r[1] + self.diff_r[3];
            average_r[3] = average_r[2] + self.diff_r[4];
            average_r[4] = average_r[3] + self.diff_r[5];
            average_r[0] /= 2.0;
            average_r[1] /= 3.0;
            average_r[2] /= 4.0;
            average_r[3] /= 5.0;
            average_r[4] /= 6.0;
            mean_a = self.diff_r[0];
            mean_b = self.diff_r[0];
            if f64::abs(average_r[4]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_r[4];
            }
            if f64::abs(average_r[3]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_r[3];
            }
            if f64::abs(average_r[2]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_r[2];
            }
            if f64::abs(average_r[1]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_r[1];
            }
            if f64::abs(average_r[0]) < f64::abs(mean_b) {
                mean_a = mean_b;
                mean_b = average_r[0];
            }
            mean_out = (mean_a + mean_b) / 2.0;
            self.stored_r[0] = self.stored_r[1] + mean_out;
            output_sample = self.stored_r[0] * body;
            output_sample += (input_sample_r - self.stored_r[0] - average_r[1]) * cojones;
            output_sample += average_r[1] * breathy;
            input_sample_r = output_sample;
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
