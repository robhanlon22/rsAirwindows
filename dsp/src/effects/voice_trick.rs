//! VoiceTrick · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("VoiceTrick", "rsvtrk", &[Parameter::new("Tone", 1.0)]);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    iir_lowpass_a: f64,
    iir_lowpass_b: f64,
    iir_lowpass_c: f64,
    iir_lowpass_d: f64,
    iir_lowpass_e: f64,
    iir_lowpass_f: f64,
    count: i32,
    lowpass_chase: f64,
    lowpass_amount: f64,
    last_lowpass: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            iir_lowpass_a: 0.0,
            iir_lowpass_b: 0.0,
            iir_lowpass_c: 0.0,
            iir_lowpass_d: 0.0,
            iir_lowpass_e: 0.0,
            iir_lowpass_f: 0.0,
            count: 0,
            lowpass_chase: 0.0,
            lowpass_amount: 1.0,
            last_lowpass: 1000.0,
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_tone] = params;
        self.lowpass_chase = f64::powf(f64::from(control_tone), 2.0);
        let lowpass_speed: f64 = 300.0 / (f64::abs(self.last_lowpass - self.lowpass_chase) + 1.0);
        self.last_lowpass = self.lowpass_chase;
        let mut inv_lowpass: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.lowpass_amount =
                (self.lowpass_amount * lowpass_speed + self.lowpass_chase) / (lowpass_speed + 1.0);
            inv_lowpass = 1.0 - self.lowpass_amount;
            let mut input_sample: f64 = (input_sample_l + input_sample_r) * 0.5;
            self.count += 1;
            if self.count > 5 {
                self.count = 0;
            }
            match self.count {
                0 => {
                    self.iir_lowpass_a =
                        self.iir_lowpass_a * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_a;
                    self.iir_lowpass_b =
                        self.iir_lowpass_b * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_b;
                    self.iir_lowpass_d =
                        self.iir_lowpass_d * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_d;
                }
                1 => {
                    self.iir_lowpass_a =
                        self.iir_lowpass_a * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_a;
                    self.iir_lowpass_c =
                        self.iir_lowpass_c * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_c;
                    self.iir_lowpass_e =
                        self.iir_lowpass_e * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_e;
                }
                2 => {
                    self.iir_lowpass_a =
                        self.iir_lowpass_a * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_a;
                    self.iir_lowpass_b =
                        self.iir_lowpass_b * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_b;
                    self.iir_lowpass_f =
                        self.iir_lowpass_f * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_f;
                }
                3 => {
                    self.iir_lowpass_a =
                        self.iir_lowpass_a * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_a;
                    self.iir_lowpass_c =
                        self.iir_lowpass_c * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_c;
                    self.iir_lowpass_d =
                        self.iir_lowpass_d * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_d;
                }
                4 => {
                    self.iir_lowpass_a =
                        self.iir_lowpass_a * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_a;
                    self.iir_lowpass_b =
                        self.iir_lowpass_b * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_b;
                    self.iir_lowpass_e =
                        self.iir_lowpass_e * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_e;
                }
                5 => {
                    self.iir_lowpass_a =
                        self.iir_lowpass_a * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_a;
                    self.iir_lowpass_c =
                        self.iir_lowpass_c * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_c;
                    self.iir_lowpass_f =
                        self.iir_lowpass_f * inv_lowpass + input_sample * self.lowpass_amount;
                    input_sample = self.iir_lowpass_f;
                }
                _ => {}
            }
            input_sample_l = -input_sample;
            input_sample_r = input_sample;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
