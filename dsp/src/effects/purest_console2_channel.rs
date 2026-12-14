//! PurestConsole2Channel · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestConsole2Channel", "rspcoe", &[]);

#[derive(Debug, Default)]
struct State {
    biquad_a: [f64; 15],
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.biquad_a[0] = 30000.0 / sample_rate;
        self.biquad_a[1] = 0.6180339887498949;
        let k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k * k * norm;
        self.biquad_a[3] = 2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.biquad_a[0] < 0.49999 {
                let mut temp_sample: f64 = self.biquad_a[2] * input_sample_l
                    + self.biquad_a[3] * self.biquad_a[7]
                    + self.biquad_a[4] * self.biquad_a[8]
                    - self.biquad_a[5] * self.biquad_a[9]
                    - self.biquad_a[6] * self.biquad_a[10];
                self.biquad_a[8] = self.biquad_a[7];
                self.biquad_a[7] = input_sample_l;
                input_sample_l = temp_sample;
                self.biquad_a[10] = self.biquad_a[9];
                self.biquad_a[9] = input_sample_l;
                temp_sample = self.biquad_a[2] * input_sample_r
                    + self.biquad_a[3] * self.biquad_a[11]
                    + self.biquad_a[4] * self.biquad_a[12]
                    - self.biquad_a[5] * self.biquad_a[13]
                    - self.biquad_a[6] * self.biquad_a[14];
                self.biquad_a[12] = self.biquad_a[11];
                self.biquad_a[11] = input_sample_r;
                input_sample_r = temp_sample;
                self.biquad_a[14] = self.biquad_a[13];
                self.biquad_a[13] = input_sample_r;
            }
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
