//! Slew3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Slew3", "rsslex", &[Parameter::new("Clampng", 0.0)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_al: f64,
    last_sample_bl: f64,
    last_sample_cl: f64,
    last_sample_ar: f64,
    last_sample_br: f64,
    last_sample_cr: f64,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_clampng] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold = f64::powf(f64::from(1.0f32 - control_clampng), 4.0) / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut clamp: f64 = (self.last_sample_bl - self.last_sample_cl) * 0.381966011250105;
            clamp -= (self.last_sample_al - self.last_sample_bl) * 0.6180339887498949;
            clamp += input_sample_l - self.last_sample_al;
            self.last_sample_cl = self.last_sample_bl;
            self.last_sample_bl = self.last_sample_al;
            self.last_sample_al = input_sample_l;
            if clamp > threshold {
                input_sample_l = self.last_sample_bl + threshold;
            }
            if -clamp > threshold {
                input_sample_l = self.last_sample_bl - threshold;
            }
            self.last_sample_al =
                self.last_sample_al * 0.381966011250105 + input_sample_l * 0.6180339887498949;
            clamp = (self.last_sample_br - self.last_sample_cr) * 0.381966011250105;
            clamp -= (self.last_sample_ar - self.last_sample_br) * 0.6180339887498949;
            clamp += input_sample_r - self.last_sample_ar;
            self.last_sample_cr = self.last_sample_br;
            self.last_sample_br = self.last_sample_ar;
            self.last_sample_ar = input_sample_r;
            if clamp > threshold {
                input_sample_r = self.last_sample_br + threshold;
            }
            if -clamp > threshold {
                input_sample_r = self.last_sample_br - threshold;
            }
            self.last_sample_ar =
                self.last_sample_ar * 0.381966011250105 + input_sample_r * 0.6180339887498949;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
