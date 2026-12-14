//! AutoPan · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "AutoPan",
    "rsautp",
    &[
        Parameter::new("Rate", 0.1),
        Parameter::new("Phase", 0.5),
        Parameter::new("Wide", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    rate_val: f64,
    oldfpd: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            rate_val: 3.0,
            oldfpd: 429496.7295,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_rate_val, control_phase, control_wide, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let drift = f64::powf(f64::from(control_rate_val), 4.0) * 0.01 / overallscale;
        let offset: f64 = std::f64::consts::PI + f64::from(control_phase) * 6.283185307179586;
        let panlaw: f64 = 1.0 - f64::powf(f64::from(control_wide), 2.0);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.rate_val += self.oldfpd * drift;
            if self.rate_val > 6.283185307179586 {
                self.rate_val = 0.0;
                self.oldfpd = 0.4294967295 + f64::from(self.noise.left) * 6.18e-11;
            } else if self.rate_val < 0.0 {
                self.rate_val = 6.283185307179586;
                self.oldfpd = 0.4294967295 + f64::from(self.noise.left) * 6.18e-11;
            }
            input_sample_l *= f64::sin(self.rate_val) + 1.0;
            input_sample_r *= f64::sin(self.rate_val + offset) + 1.0;
            let mid: f64 = (input_sample_l + input_sample_r) * panlaw;
            let side: f64 = input_sample_l - input_sample_r;
            input_sample_l = (mid + side) / 4.0;
            input_sample_r = (mid - side) / 4.0;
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
