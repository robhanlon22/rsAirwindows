//! RingModulatorMono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "RingModulatorMono",
    "rsrmon",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Soar", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    sine_pos: f64,
    inc_a: f64,
    inc_b: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sine_pos: 0.0,
            inc_a: 0.0,
            inc_b: 0.0,
            fpd: 123456789,
        }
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
        let &[control_freq, control_soar, control_dry_wet] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.inc_a = self.inc_b;
        self.inc_b = f64::powf(f64::from(control_freq), 5.0) / overallscale;
        let soar: f64 = 0.3 - f64::from(control_soar) * 0.3;
        let wet = f64::powf(f64::from(control_dry_wet), 2.0);
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let mut input_sample: f64 = crate::noise::denormal(*left_sample, self.fpd);
            let dry_sample: f64 = input_sample;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let inc: f64 = self.inc_a * temp + self.inc_b * (1.0 - temp);
            self.sine_pos += inc;
            if self.sine_pos > 6.283185307179586 {
                self.sine_pos -= 6.283185307179586;
            }
            let sin_result = f64::sin(self.sine_pos);
            let mut out: f64 = 0.0;
            let mut sn_m = f64::abs(sin_result) + soar * soar;
            let mut in_m = f64::abs(input_sample);
            if in_m < sn_m {
                in_m = f64::abs(sin_result);
                sn_m = f64::abs(input_sample) + soar * soar;
            }
            if input_sample > 0.0 && sin_result > 0.0 {
                out = f64::max(f64::sqrt(f64::abs(in_m) / sn_m) * sn_m - soar, 0.0);
            }
            if input_sample < 0.0 && sin_result > 0.0 {
                out = f64::min(-f64::sqrt(f64::abs(in_m) / sn_m) * sn_m + soar, 0.0);
            }
            if input_sample > 0.0 && sin_result < 0.0 {
                out = f64::min(-f64::sqrt(f64::abs(in_m) / sn_m) * sn_m + soar, 0.0);
            }
            if input_sample < 0.0 && sin_result < 0.0 {
                out = f64::max(f64::sqrt(f64::abs(in_m) / sn_m) * sn_m - soar, 0.0);
            }
            input_sample = out;
            if wet != 1.0 {
                input_sample = input_sample * wet + dry_sample * (1.0 - wet);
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
