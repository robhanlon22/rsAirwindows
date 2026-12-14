//! curvemono · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>("curvemono", "rscrvm", &[]);

#[derive(Debug)]
struct State {
    gain: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            gain: 1.0,
            fpd: 123456789,
        }
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample: f64 = crate::noise::denormal(*left_sample, self.fpd);
            input_sample *= 0.5;
            self.gain = self.gain.clamp(0.0078125, 1.0);
            input_sample *= self.gain;
            self.gain += f64::sin(if f64::abs(input_sample * 4.0) > 1.0 {
                4.0
            } else {
                f64::abs(input_sample * 4.0)
            }) * f64::powf(input_sample, 4.0);
            input_sample *= 2.0;

            let expon: i32 = crate::noise::exponent(f64::from(input_sample as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample += (f64::from(self.fpd) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample;
        }
    }
}
