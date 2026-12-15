//! OneCornerClip · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
    noise: noise::Stereo,
    last_sample_l: f64,
    last_sample_r: f64,
}

/// Return the rounded corner and the threshold for the next sample.
fn corner(previous: f64, threshold: f64, voicing: f64) -> (f64, f64) {
    if voicing == 1.0 {
        if threshold == 0.0 {
            // Even denormal noise can keep triggering a zero threshold.
            let sample = math::release(previous);
            return (sample, sample);
        }
        // After a polarity reversal the target can cross zero. That would
        // clip silence to the previous sample for the rest of the block.
        if previous * threshold <= 0.0 {
            return (previous, threshold);
        }
    }
    let sample = previous * voicing + threshold * (1.0 - voicing);
    (sample, sample)
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_input,
            control_pos_thr,
            control_neg_thr,
            control_voicing,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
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
        let mut clip_engage: bool;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            if input_gain != 1.0 {
                input_sample_l *= input_gain;
                input_sample_r *= input_gain;
                clip_engage = true;
            } else {
                clip_engage = false;
            }
            if input_sample_l > pos_target_l {
                (input_sample_l, pos_target_l) = corner(self.last_sample_l, pos_threshold, voicing);
                clip_engage = true;
            } else {
                pos_target_l = pos_threshold;
            }
            if input_sample_r > pos_target_r {
                (input_sample_r, pos_target_r) = corner(self.last_sample_r, pos_threshold, voicing);
                clip_engage = true;
            } else {
                pos_target_r = pos_threshold;
            }
            if input_sample_l < neg_target_l {
                (input_sample_l, neg_target_l) = corner(self.last_sample_l, neg_threshold, voicing);
                clip_engage = true;
            } else {
                neg_target_l = neg_threshold;
            }
            if input_sample_r < neg_target_r {
                (input_sample_r, neg_target_r) = corner(self.last_sample_r, neg_threshold, voicing);
                clip_engage = true;
            } else {
                neg_target_r = neg_threshold;
            }
            self.last_sample_l = input_sample_l;
            self.last_sample_r = input_sample_r;
            [input_sample_l, input_sample_r] =
                math::mix(dry, [input_sample_l, input_sample_r], wet);
            noise::xorshift(&mut self.noise.left);
            noise::xorshift(&mut self.noise.right);
            if precision.is_single() {
                noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clipped_polarity_reversal_cannot_hold_dc_for_the_rest_of_the_block() {
        for precision in [Precision::Double, Precision::Single] {
            let mut state = State::default();
            let mut left = [0.0; 1024];
            left[..2].copy_from_slice(&[-0.4, 0.8]);
            let mut right = left.map(|x| -x);
            state.render(
                precision,
                44_100.0,
                &[1.0 / 3.0, 0.5, 0.5, 1.0, 1.0],
                &mut left,
                &mut right,
            );
            for sample in left[2..].iter().chain(&right[2..]) {
                assert!(sample.abs() < 1e-6, "{precision:?} held {sample}");
            }
        }
    }
}
