//! OrbitKick · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "OrbitKick",
    "rsorbt",
    &[
        Parameter::new("Drop", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Start", 0.5),
        Parameter::new("Finish", 0.5),
        Parameter::new("Thresh", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    orbit: f64,
    position: f64,
    speed: f64,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_drop, control_shape, control_start, control_finish, control_thresh, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let drop: f64 = 1.0 + f64::from(control_drop) * (0.001 / overallscale);
        let zone = f64::from(control_shape) * 0.01;
        let start = f64::from(control_start);
        let mut envelope: f64 = 9.0 - (1.0 - f64::powf(1.0 - f64::from(control_finish), 2.0)) * 4.0;
        envelope *= start * 0.4 + 0.6;
        let threshold = f64::powf(f64::from(control_thresh), 3.0);
        let mut wet = f64::from(control_dry_wet) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        if wet > 1.0 {
            wet = 1.0;
        }
        if dry > 1.0 {
            dry = 1.0;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if input_sample_l > self.speed * start * 2.0 && input_sample_l > threshold {
                self.speed = input_sample_l * start;
            }
            if input_sample_r > self.speed * start * 2.0 && input_sample_r > threshold {
                self.speed = input_sample_r * start;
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
            input_sample_l = {
                input_sample_r = self.orbit * 2.0;
                input_sample_r
            };
            input_sample_l = input_sample_l * wet + dry_sample_l * dry;
            input_sample_r = input_sample_r * wet + dry_sample_r * dry;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
