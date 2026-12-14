//! Console9ChannelMono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "Console9ChannelMono",
    "rscn9m",
    &[Parameter::new("Fader", 0.5)],
);

#[derive(Debug)]
struct State {
    in_trim_a: f64,
    in_trim_b: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            fpd: 123456789,
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_fader] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let mut input_sample: f64 = crate::noise::denormal(*left_sample, self.fpd);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let mut gain: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            if gain > 1.0 {
                gain *= gain;
            }
            if gain < 1.0 {
                gain = 1.0 - f64::powf(1.0 - gain, 2.0);
            }
            gain *= 0.763932022500211;
            input_sample *= gain;
            input_sample *= 0.618033988749895;
            if input_sample > 1.0 {
                input_sample = 1.0;
            } else if input_sample > 0.0 {
                input_sample = -f64::exp_m1(f64::ln_1p(-input_sample) * 1.618033988749895);
            }
            if input_sample < -1.0 {
                input_sample = -1.0;
            } else if input_sample < 0.0 {
                input_sample = f64::exp_m1(f64::ln_1p(input_sample) * 1.618033988749895);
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
