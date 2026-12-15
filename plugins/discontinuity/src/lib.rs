//! Discontinuity · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, propagation};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Discontinuity",
    "rsdisc",
    &[Parameter::new("Top dB", 0.5).linear(70.0, 140.0).unit("dB")],
);

#[derive(Default)]
struct Channel([propagation::Discontinuity; 3]);

impl Channel {
    fn process(&mut self, input: f64, gain: f64) -> f64 {
        let mut signal = (input * gain).clamp(-0.222, 0.222);
        for delay in &mut self.0 {
            signal = delay.process(signal);
        }
        signal / gain
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let gain = propagation::Discontinuity::gain(params[0], sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| self.channels[ch].process(dry[ch], gain));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
