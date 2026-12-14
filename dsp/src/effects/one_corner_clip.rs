//! OneCornerClip · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "OneCornerClip",
    "rscorn",
    &[
        Parameter::new("Input", 0.333_333_34).linear(-12.0, 24.0),
        Parameter::new("Pos Thr", 0.966).decibels(),
        Parameter::new("Neg Thr", 0.966).decibels(),
        Parameter::new("Voicing", 0.618),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    last_sample_r: f64,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_pos_thr, control_neg_thr, control_voicing, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let input_gain = f64::powf(10.0, (f64::from(control_input) * 36.0 - 12.0) / 20.0);
        let pos_threshold = f64::from(control_pos_thr);
        let mut pos_target_l: f64 = pos_threshold;
        let mut pos_target_r: f64 = pos_threshold;
        let neg_threshold: f64 = f64::from(-control_neg_thr);
        let mut neg_target_l: f64 = neg_threshold;
        let mut neg_target_r: f64 = neg_threshold;
        let mut voicing = f64::from(control_voicing);
        if voicing == 0.618 {
            voicing = 0.6180339887498949;
        }
        if overallscale > 0.0 {
            voicing /= overallscale;
        }
        voicing = voicing.clamp(0.0, 1.0);
        let inverse_hardness: f64 = 1.0 - voicing;
        let mut clip_engage: bool;
        let wet = f64::from(control_dry_wet);
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            if input_gain != 1.0 {
                input_sample_l *= input_gain;
                input_sample_r *= input_gain;
                clip_engage = true;
            } else {
                clip_engage = false;
            }
            if input_sample_l > pos_target_l {
                input_sample_l = self.last_sample_l * voicing + pos_threshold * inverse_hardness;
                pos_target_l = input_sample_l;
                clip_engage = true;
            } else {
                pos_target_l = pos_threshold;
            }
            if input_sample_r > pos_target_r {
                input_sample_r = self.last_sample_r * voicing + pos_threshold * inverse_hardness;
                pos_target_r = input_sample_r;
                clip_engage = true;
            } else {
                pos_target_r = pos_threshold;
            }
            if input_sample_l < neg_target_l {
                input_sample_l = self.last_sample_l * voicing + neg_threshold * inverse_hardness;
                neg_target_l = input_sample_l;
                clip_engage = true;
            } else {
                neg_target_l = neg_threshold;
            }
            if input_sample_r < neg_target_r {
                input_sample_r = self.last_sample_r * voicing + neg_threshold * inverse_hardness;
                neg_target_r = input_sample_r;
                clip_engage = true;
            } else {
                neg_target_r = neg_threshold;
            }
            self.last_sample_l = input_sample_l;
            self.last_sample_r = input_sample_r;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            if precision.is_single() {
                crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
            }
            if !clip_engage {
                input_sample_l = *left_sample;
                input_sample_r = *right_sample;
            }
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
