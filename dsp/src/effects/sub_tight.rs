//! SubTight · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SubTight",
    "rssbtg",
    &[Parameter::new("Trim", 0.3), Parameter::new("Steep", 0.5)],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    sub_l: [f64; 22],
    sub_r: [f64; 22],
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
        let &[control_trim, control_steep] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut sub_stages: i32 = (f64::powf(f64::from(control_steep), 2.0) * 16.0) as i32;
        if sub_stages < 1 {
            sub_stages = 1;
        }
        let sub_trim: f64 = f64::powf(
            f64::from(control_trim) * 0.3 + f64::powf(f64::from(control_steep), 2.0) * 0.2,
            f64::from(sub_stages),
        ) / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut sub_sample_l: f64 = input_sample_l * sub_trim;
            let mut sub_sample_r: f64 = input_sample_r * sub_trim;
            for stage in 0..sub_stages as usize {
                sub_sample_l = crate::math::bass_stage(&mut self.sub_l[stage], sub_sample_l);
                sub_sample_r = crate::math::bass_stage(&mut self.sub_r[stage], sub_sample_r);
            }
            if sub_stages % 2 > 0 {
                sub_sample_l = -sub_sample_l;
                sub_sample_r = -sub_sample_r;
            }
            sub_sample_l = sub_sample_l.clamp(-0.25, 0.25);
            sub_sample_r = sub_sample_r.clamp(-0.25, 0.25);
            input_sample_l -= sub_sample_l * 16.0;
            input_sample_r -= sub_sample_r * 16.0;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
