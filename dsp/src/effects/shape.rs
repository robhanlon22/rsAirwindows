//! Shape · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Shape",
    "rsshap",
    &[Parameter::new("Shape", 0.5), Parameter::new("Neg/Pos", 0.5)],
);

#[derive(Debug, Default)]
struct State {
    fix_a: crate::biquad::Stereo,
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
        let &[control_shape, control_neg_pos] = params;
        let shape: f64 = -(f64::from(control_shape) * 2.0 - 1.0);
        let mut gainstage = f64::abs(shape) + 0.01;
        let offset = f64::from(control_neg_pos) * 2.0 - 1.0;
        let mut post_offset: f64 = 0.0;
        if shape > 0.0 {
            gainstage += 0.99;
            post_offset = f64::sin(offset);
        }
        if shape < 0.0 {
            post_offset = f64::asin(offset);
        }
        let mut cutoff: f64 = 25000.0 / sample_rate;
        if cutoff > 0.49 {
            cutoff = 0.49;
        }
        self.fix_a.freq = cutoff;
        self.fix_a.reso = 0.70710678;
        self.fix_a.tune_lowpass();
        self.fix_a.s_l1 = 0.0;
        self.fix_a.s_l2 = 0.0;
        self.fix_a.s_r1 = 0.0;
        self.fix_a.s_r2 = 0.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut out_sample: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            input_sample_l *= gainstage;
            input_sample_l += offset;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            if shape > 0.0 {
                input_sample_l = f64::sin(input_sample_l);
            }
            if shape < 0.0 {
                input_sample_l = f64::asin(input_sample_l);
            }
            input_sample_l -= post_offset;
            input_sample_l = input_sample_l / gainstage * f64::abs(shape)
                + dry_sample_l * (1.0 - f64::abs(shape));
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_r *= gainstage;
            input_sample_r += offset;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if shape > 0.0 {
                input_sample_r = f64::sin(input_sample_r);
            }
            if shape < 0.0 {
                input_sample_r = f64::asin(input_sample_r);
            }
            input_sample_r -= post_offset;
            input_sample_r = input_sample_r / gainstage * f64::abs(shape)
                + dry_sample_r * (1.0 - f64::abs(shape));
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
