//! PurestWarm2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestWarm2",
    "rspuwn",
    &[
        Parameter::new("Dry/Pos", 0.0),
        Parameter::new("Dry/Neg", 0.0),
    ],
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
        let &[control_dry_pos, control_dry_neg] = params;
        let pos = f64::from(control_dry_pos);
        let neg = f64::from(control_dry_neg);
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
            let mut out_sample: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            if input_sample_l > 0.0 {
                input_sample_l = f64::sin(input_sample_l * 1.57079634 * pos) / 1.57079634
                    + input_sample_l * (1.0 - pos);
            }
            if input_sample_l < 0.0 {
                input_sample_l = f64::sin(input_sample_l * 1.57079634 * neg) / 1.57079634
                    + input_sample_l * (1.0 - neg);
            }
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
            if input_sample_r > 0.0 {
                input_sample_r = f64::sin(input_sample_r * 1.57079634 * pos) / 1.57079634
                    + input_sample_r * (1.0 - pos);
            }
            if input_sample_r < 0.0 {
                input_sample_r = f64::sin(input_sample_r * 1.57079634 * neg) / 1.57079634
                    + input_sample_r * (1.0 - neg);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
