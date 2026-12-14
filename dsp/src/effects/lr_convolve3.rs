//! LRConvolve3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "LRConvolve3",
    "rslrcx",
    &[
        Parameter::new("Smooth", 0.0),
        Parameter::new("Channel", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_sample: f64,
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
        let &[control_smooth, control_channel] = params;
        let overallscale = crate::math::scale(sample_rate);
        let smooth = f64::powf(f64::from(control_smooth), 4.0) * (0.5 / overallscale);
        let channel = f64::from(control_channel);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut carrier: f64 = input_sample_l;
            let mut modulate = f64::abs(input_sample_r);
            if channel > 0.5 {
                carrier = input_sample_r;
                modulate = f64::abs(input_sample_l);
            }
            if self.iir_sample < modulate {
                self.iir_sample = modulate;
            }
            modulate = self.iir_sample * smooth + modulate * (1.0 - smooth);
            if carrier > 0.0 && modulate > 0.0 {
                carrier = f64::sqrt(carrier / modulate) * modulate;
            }
            if carrier < 0.0 && modulate > 0.0 {
                carrier = -f64::sqrt(-carrier / modulate) * modulate;
            }
            input_sample_l = {
                input_sample_r = carrier;
                input_sample_r
            };
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
