//! ShortBuss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ShortBuss",
    "rsshrt",
    &[
        Parameter::new("ShortBs", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    sb_sample_l: f64,
    sb_sample_r: f64,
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
        let &[control_short_bs, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let sb_scale: f64 = f64::powf(f64::from(control_short_bs) * 2.0 - 1.0, 3.0) * 0.001
            / f64::sqrt(overallscale);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l += 2.0 * input_sample_l * input_sample_l * self.sb_sample_l;
            self.sb_sample_l += (input_sample_l - f64::sin(input_sample_l)) * sb_scale;
            self.sb_sample_l = f64::sin(self.sb_sample_l * 0.015625) * 64.0;
            input_sample_r += 2.0 * input_sample_r * input_sample_r * self.sb_sample_r;
            self.sb_sample_r += (input_sample_r - f64::sin(input_sample_r)) * sb_scale;
            self.sb_sample_r = f64::sin(self.sb_sample_r * 0.015625) * 64.0;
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
