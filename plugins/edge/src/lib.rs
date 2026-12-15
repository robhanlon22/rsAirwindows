//! Edge · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, biquad, console, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Edge",
    "rsedge",
    &[
        Parameter::new("Gain", 0.1),
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bass: [f64; 2],
    filters: [biquad::Stereo; 7],
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, lowpass, highpass, pad, wet] = params.map(f64::from);
        let gain = gain * 4.0 + 0.5;
        let cutoff = (lowpass * 25000.0 / rate).clamp(0.001, 0.49);
        let amount = (highpass.powf(3.0) * 0.5).max(1e-8) / math::scale(rate);
        biquad::retune_drive(&mut self.filters, cutoff);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let dry = [*l, *r];
            let mut frame: [f64; 2] = std::array::from_fn(|i| {
                if self.bass[i].abs() < 1.18e-33 {
                    self.bass[i] = 0.0;
                }
                console::channel::highpass(input[i], &mut self.bass[i], amount)
            });
            for (index, filter) in self.filters.iter_mut().enumerate() {
                if index != 0 {
                    frame = frame.map(|x| (x * gain).clamp(-1.0, 1.0));
                }
                frame = [filter.left(frame[0]), filter.right(frame[1])];
            }
            let output = std::array::from_fn(|i| frame[i] * wet * pad + dry[i] * (1.0 - wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
