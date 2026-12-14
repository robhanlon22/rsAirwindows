//! Swell · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Swell",
    "rsswel",
    &[
        Parameter::new("Thresh", 0.9),
        Parameter::new("Swell", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    swell_l: f64,
    swell_r: f64,
    louder_l: bool,
    louder_r: bool,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresh, control_swell, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold_on = f64::powf(f64::from(control_thresh), 2.0) * f64::from(control_swell);
        let speed_on = f64::powf(f64::from(control_swell), 2.0) * 0.001 / overallscale;
        let threshold_off: f64 = threshold_on * f64::from(control_swell);
        let speed_off: f64 = f64::from(control_swell.sin()) * 0.01 / overallscale;
        let wet = f64::from(control_dry_wet);
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            if f64::abs(input_sample_l) > threshold_on && !self.louder_l {
                self.louder_l = true;
            }
            if f64::abs(input_sample_l) < threshold_off && self.louder_l {
                self.louder_l = false;
            }
            if self.louder_l {
                self.swell_l = self.swell_l * (1.0 - speed_on) + speed_on;
            } else {
                self.swell_l *= 1.0 - speed_off;
            }
            input_sample_l *= self.swell_l;
            if f64::abs(input_sample_r) > threshold_on && !self.louder_r {
                self.louder_r = true;
            }
            if f64::abs(input_sample_r) < threshold_off && self.louder_r {
                self.louder_r = false;
            }
            if self.louder_r {
                self.swell_r = self.swell_r * (1.0 - speed_on) + speed_on;
            } else {
                self.swell_r *= 1.0 - speed_off;
            }
            input_sample_r *= self.swell_r;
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
