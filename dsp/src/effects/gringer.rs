//! Gringer · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Gringer", "rsgrin", &[]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    inband_l: [f64; 9],
    outband_l: [f64; 9],
    inband_r: [f64; 9],
    outband_r: [f64; 9],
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
        let overallscale = crate::math::scale(sample_rate);
        self.inband_l[0] = 0.025 / overallscale;
        self.outband_l[0] = 0.025 / overallscale;
        self.inband_l[1] = 0.001;
        self.outband_l[1] = 0.001;
        self.inband_r[0] = 0.025 / overallscale;
        self.outband_r[0] = 0.025 / overallscale;
        self.inband_r[1] = 0.001;
        self.outband_r[1] = 0.001;
        let mut k = f64::tan(std::f64::consts::PI * self.inband_l[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.inband_l[1] + k * k);
        self.inband_l[2] = k / self.inband_l[1] * norm;
        self.inband_l[4] = -self.inband_l[2];
        self.inband_l[5] = 2.0 * (k * k - 1.0) * norm;
        self.inband_l[6] = (1.0 - k / self.inband_l[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.outband_l[0]);
        norm = 1.0 / (1.0 + k / self.outband_l[1] + k * k);
        self.outband_l[2] = k / self.outband_l[1] * norm;
        self.outband_l[4] = -self.outband_l[2];
        self.outband_l[5] = 2.0 * (k * k - 1.0) * norm;
        self.outband_l[6] = (1.0 - k / self.outband_l[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.inband_r[0]);
        norm = 1.0 / (1.0 + k / self.inband_r[1] + k * k);
        self.inband_r[2] = k / self.inband_r[1] * norm;
        self.inband_r[4] = -self.inband_r[2];
        self.inband_r[5] = 2.0 * (k * k - 1.0) * norm;
        self.inband_r[6] = (1.0 - k / self.inband_r[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.outband_r[0]);
        norm = 1.0 / (1.0 + k / self.outband_r[1] + k * k);
        self.outband_r[2] = k / self.outband_r[1] * norm;
        self.outband_r[4] = -self.outband_r[2];
        self.outband_r[5] = 2.0 * (k * k - 1.0) * norm;
        self.outband_r[6] = (1.0 - k / self.outband_r[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            let mut temp_sample: f64 = input_sample_l * self.inband_l[2] + self.inband_l[7];
            self.inband_l[7] = -(temp_sample * self.inband_l[5]) + self.inband_l[8];
            self.inband_l[8] = input_sample_l * self.inband_l[4] - temp_sample * self.inband_l[6];
            input_sample_l = f64::abs(temp_sample);
            temp_sample = input_sample_r * self.inband_r[2] + self.inband_r[7];
            self.inband_r[7] = -(temp_sample * self.inband_r[5]) + self.inband_r[8];
            self.inband_r[8] = input_sample_r * self.inband_r[4] - temp_sample * self.inband_r[6];
            input_sample_r = f64::abs(temp_sample);
            temp_sample = input_sample_l * self.outband_l[2] + self.outband_l[7];
            self.outband_l[7] = -(temp_sample * self.outband_l[5]) + self.outband_l[8];
            self.outband_l[8] =
                input_sample_l * self.outband_l[4] - temp_sample * self.outband_l[6];
            input_sample_l = temp_sample;
            temp_sample = input_sample_r * self.outband_r[2] + self.outband_r[7];
            self.outband_r[7] = -(temp_sample * self.outband_r[5]) + self.outband_r[8];
            self.outband_r[8] =
                input_sample_r * self.outband_r[4] - temp_sample * self.outband_r[6];
            input_sample_r = temp_sample;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r = f64::asin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
