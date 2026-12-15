//! RetroBass · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("RetroBass", "rsrtbs", &[Parameter::new("Freq", 0.5)]);

use airwindows_dsp::console::strip::RetroBass;

#[derive(Default)]
struct State {
    channels: [RetroBass; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let amount = (f64::from(params[0]) * 0.5).powf(2.0) / math::scale(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].process(input[i], amount));
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
