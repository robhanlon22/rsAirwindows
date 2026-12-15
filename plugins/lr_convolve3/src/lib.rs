//! LRConvolve3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
    noise: noise::Stereo,
}

impl State {
    fn modulate(&mut self, carrier: f64, input: f64, smooth: f64) -> f64 {
        let level = input.abs();
        self.iir_sample = self.iir_sample.max(level);
        let envelope = self.iir_sample * smooth + level * (1.0 - smooth);
        if envelope > 0.0 {
            ((carrier.abs() / envelope).sqrt() * envelope).copysign(carrier)
        } else {
            carrier
        }
    }
}
impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_smooth, control_channel] = params;
        let overallscale = math::scale(sample_rate);
        let smooth = f64::powf(f64::from(control_smooth), 4.0) * (0.5 / overallscale);
        let channel = f64::from(control_channel);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = if channel > 0.5 {
                self.modulate(input[1], input[0], smooth)
            } else {
                self.modulate(input[0], input[1], smooth)
            };
            [*l, *r] = self.noise.output_decorrelated([output; 2], precision);
        }
    }
}
