//! DeHiss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeHiss",
    "rsDehs",
    &[
        Parameter::new("Thresh", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    stored_l: [f64; 2],
    diff_l: [f64; 6],
    gate_l: f64,
    raw_l: f64,
    stored_r: [f64; 2],
    diff_r: [f64; 6],
    gate_r: f64,
    raw_r: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            stored_l: [0.0; 2],
            diff_l: [0.0; 6],
            gate_l: 1.0,
            raw_l: 2.0,
            stored_r: [0.0; 2],
            diff_r: [0.0; 6],
            gate_r: 1.0,
            raw_r: 2.0,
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

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresh, control_dry_wet] = params;
        let mut mean_al: f64;
        let mut mean_bl: f64;
        let mut mean_out_l: f64 = 0.0;
        let mut mean_last_l: f64;
        let mut average_l: [f64; 5] = [0.0; 5];
        let mut mean_ar: f64;
        let mut mean_br: f64;
        let mut mean_out_r: f64 = 0.0;
        let mut mean_last_r: f64;
        let mut average_r: [f64; 5] = [0.0; 5];
        let threshold = f64::powf(f64::from(control_thresh), 9.0);
        let wet = f64::from(control_dry_wet);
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
            average_l[4] = (self.diff_l[0]
                + self.diff_l[1]
                + self.diff_l[2]
                + self.diff_l[3]
                + self.diff_l[4]
                + self.diff_l[5])
                / 6.0;
            average_l[3] = (self.diff_l[0]
                + self.diff_l[1]
                + self.diff_l[2]
                + self.diff_l[3]
                + self.diff_l[4])
                / 5.0;
            average_l[2] =
                (self.diff_l[0] + self.diff_l[1] + self.diff_l[2] + self.diff_l[3]) / 4.0;
            average_l[1] = (self.diff_l[0] + self.diff_l[1] + self.diff_l[2]) / 3.0;
            average_l[0] = (self.diff_l[0] + self.diff_l[1]) / 2.0;
            mean_al = self.diff_l[0];
            mean_bl = self.diff_l[0];
            if f64::abs(average_l[4]) < f64::abs(mean_bl) {
                mean_al = mean_bl;
                mean_bl = average_l[4];
            }
            if f64::abs(average_l[3]) < f64::abs(mean_bl) {
                mean_al = mean_bl;
                mean_bl = average_l[3];
            }
            if f64::abs(average_l[2]) < f64::abs(mean_bl) {
                mean_al = mean_bl;
                mean_bl = average_l[2];
            }
            if f64::abs(average_l[1]) < f64::abs(mean_bl) {
                mean_al = mean_bl;
                mean_bl = average_l[1];
            }
            if f64::abs(average_l[0]) < f64::abs(mean_bl) {
                mean_al = mean_bl;
                mean_bl = average_l[0];
            }
            mean_last_l = mean_out_l;
            mean_out_l = (mean_al + mean_bl) / 2.0;
            if self.raw_l > 0.0 {
                self.raw_l -= 0.001;
            }
            if f64::abs(input_sample_l) > threshold {
                self.gate_l = 1.0;
                self.raw_l = 2.0;
            } else {
                self.gate_l *= 0.999;
                if threshold > 0.0 {
                    self.gate_l += f64::abs(input_sample_l) / threshold * 0.001;
                }
            }
            if f64::abs(mean_out_l) > threshold || f64::abs(mean_last_l) > threshold {
            } else {
                self.stored_l[0] = self.stored_l[1] + mean_out_l * self.gate_l;
            }
            if self.raw_l < 1.0 {
                input_sample_l =
                    input_sample_l * self.raw_l + self.stored_l[0] * (1.0 - self.raw_l);
            }
            self.stored_r[1] = self.stored_r[0];
            self.stored_r[0] = input_sample_r;
            self.diff_r[5] = self.diff_r[4];
            self.diff_r[4] = self.diff_r[3];
            self.diff_r[3] = self.diff_r[2];
            self.diff_r[2] = self.diff_r[1];
            self.diff_r[1] = self.diff_r[0];
            self.diff_r[0] = self.stored_r[0] - self.stored_r[1];
            average_r[4] = (self.diff_r[0]
                + self.diff_r[1]
                + self.diff_r[2]
                + self.diff_r[3]
                + self.diff_r[4]
                + self.diff_r[5])
                / 6.0;
            average_r[3] = (self.diff_r[0]
                + self.diff_r[1]
                + self.diff_r[2]
                + self.diff_r[3]
                + self.diff_r[4])
                / 5.0;
            average_r[2] =
                (self.diff_r[0] + self.diff_r[1] + self.diff_r[2] + self.diff_r[3]) / 4.0;
            average_r[1] = (self.diff_r[0] + self.diff_r[1] + self.diff_r[2]) / 3.0;
            average_r[0] = (self.diff_r[0] + self.diff_r[1]) / 2.0;
            mean_ar = self.diff_r[0];
            mean_br = self.diff_r[0];
            if f64::abs(average_r[4]) < f64::abs(mean_br) {
                mean_ar = mean_br;
                mean_br = average_r[4];
            }
            if f64::abs(average_r[3]) < f64::abs(mean_br) {
                mean_ar = mean_br;
                mean_br = average_r[3];
            }
            if f64::abs(average_r[2]) < f64::abs(mean_br) {
                mean_ar = mean_br;
                mean_br = average_r[2];
            }
            if f64::abs(average_r[1]) < f64::abs(mean_br) {
                mean_ar = mean_br;
                mean_br = average_r[1];
            }
            if f64::abs(average_r[0]) < f64::abs(mean_br) {
                mean_ar = mean_br;
                mean_br = average_r[0];
            }
            mean_last_r = mean_out_r;
            mean_out_r = (mean_ar + mean_br) / 2.0;
            if self.raw_r > 0.0 {
                self.raw_r -= 0.001;
            }
            if f64::abs(input_sample_r) > threshold {
                self.gate_r = 1.0;
                self.raw_r = 2.0;
            } else {
                self.gate_r *= 0.999;
                if threshold > 0.0 {
                    self.gate_r += f64::abs(input_sample_r) / threshold * 0.001;
                }
            }
            if f64::abs(mean_out_r) > threshold || f64::abs(mean_last_r) > threshold {
            } else {
                self.stored_r[0] = self.stored_r[1] + mean_out_r * self.gate_r;
            }
            if self.raw_r < 1.0 {
                input_sample_r =
                    input_sample_r * self.raw_r + self.stored_r[0] * (1.0 - self.raw_r);
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
