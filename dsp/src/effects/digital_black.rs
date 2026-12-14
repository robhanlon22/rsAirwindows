//! DigitalBlack · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DigitalBlack",
    "rsdgbk",
    &[
        Parameter::new("Thresh", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    was_negative_l: bool,
    zero_cross_l: i32,
    gateroller_l: f64,
    was_negative_r: bool,
    zero_cross_r: i32,
    gateroller_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresh, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold = f64::powf(f64::from(control_thresh), 4.0) / 3.0 + 0.00018;
        let release: f64 = 0.0064 / overallscale;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if input_sample_l > 0.0 {
                if self.was_negative_l {
                    self.zero_cross_l = 0;
                }
                self.was_negative_l = false;
            } else {
                self.zero_cross_l = i32::wrapping_add(self.zero_cross_l, 1);
                self.was_negative_l = true;
            }
            if input_sample_r > 0.0 {
                if self.was_negative_r {
                    self.zero_cross_r = 0;
                }
                self.was_negative_r = false;
            } else {
                self.zero_cross_r = i32::wrapping_add(self.zero_cross_r, 1);
                self.was_negative_r = true;
            }
            if self.zero_cross_l > 6000 {
                self.zero_cross_l = 6000;
            }
            if self.zero_cross_r > 6000 {
                self.zero_cross_r = 6000;
            }
            if f64::abs(input_sample_l) > threshold {
                if self.gateroller_l < f64::from(self.zero_cross_l) {
                    self.gateroller_l = f64::from(self.zero_cross_l);
                }
            } else {
                self.gateroller_l -= release;
            }
            if f64::abs(input_sample_r) > threshold {
                if self.gateroller_r < f64::from(self.zero_cross_r) {
                    self.gateroller_r = f64::from(self.zero_cross_r);
                }
            } else {
                self.gateroller_r -= release;
            }
            if self.gateroller_l < 0.0 {
                self.gateroller_l = 0.0;
            }
            if self.gateroller_r < 0.0 {
                self.gateroller_r = 0.0;
            }
            let mut gate: f64 = 1.0;
            if self.gateroller_l < 1.0 {
                gate = self.gateroller_l;
            }
            let mut bridgerectifier: f64 = 1.0 - f64::cos(f64::abs(input_sample_l));
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * gate + bridgerectifier * (1.0 - gate);
            } else {
                input_sample_l = input_sample_l * gate - bridgerectifier * (1.0 - gate);
            }
            if gate == 0.0 && f64::abs(input_sample_l * 3.0) < threshold {
                input_sample_l = 0.0;
            }
            gate = 1.0;
            if self.gateroller_r < 1.0 {
                gate = self.gateroller_r;
            }
            bridgerectifier = 1.0 - f64::cos(f64::abs(input_sample_r));
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * gate + bridgerectifier * (1.0 - gate);
            } else {
                input_sample_r = input_sample_r * gate - bridgerectifier * (1.0 - gate);
            }
            if gate == 0.0 && f64::abs(input_sample_r * 3.0) < threshold {
                input_sample_r = 0.0;
            }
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
