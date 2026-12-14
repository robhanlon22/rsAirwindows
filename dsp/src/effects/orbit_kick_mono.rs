//! OrbitKickMono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "OrbitKickMono",
    "rsorbm",
    &[
        Parameter::new("Drop", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Start", 0.5),
        Parameter::new("Finish", 0.5),
        Parameter::new("Threshold", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    orbit: f64,
    position: f64,
    speed: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            orbit: 0.0,
            position: 0.0,
            speed: 0.0,
            fpd: 123456789,
        }
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_drop, control_shape, control_start, control_finish, control_threshold, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let drop: f64 = 1.0 + f64::from(control_drop) * (0.001 / overallscale);
        let zone = f64::from(control_shape) * 0.01;
        let start = f64::from(control_start);
        let mut envelope: f64 = 9.0 - (1.0 - f64::powf(1.0 - f64::from(control_finish), 2.0)) * 4.0;
        envelope *= start * 0.4 + 0.6;
        let threshold = f64::powf(f64::from(control_threshold), 3.0);
        let mut wet = f64::from(control_dry_wet) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        if wet > 1.0 {
            wet = 1.0;
        }
        if dry > 1.0 {
            dry = 1.0;
        }
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample: f64 = crate::noise::denormal(*left_sample, self.fpd);
            let dry_sample: f64 = input_sample;
            if input_sample > self.speed * start * 2.0 && input_sample > threshold {
                self.speed = input_sample * start;
            }
            self.position += self.speed * start;
            self.speed /= drop + self.speed * zone * start;
            if self.position > 31415.92653589793 {
                self.position -= 31415.92653589793;
            }
            self.orbit += f64::cos(self.position) * 0.001;
            self.orbit *= 0.998272;
            let apply_speed: f64 = f64::cbrt(self.speed) * envelope;
            if apply_speed < 1.0 {
                self.orbit *= apply_speed;
            }
            input_sample = self.orbit * 2.0;
            input_sample = input_sample * wet + dry_sample * dry;

            let expon: i32 = crate::noise::exponent(f64::from(input_sample as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample += (f64::from(self.fpd) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample;
        }
    }
}
