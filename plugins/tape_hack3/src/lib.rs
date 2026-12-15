//! TapeHack3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::purest;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeHack3",
    "rstha3",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    gain: purest::Fader,
    trim: purest::Fader,
    blend: purest::Fader,
    compensation: [purest::Compensation; 2],
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[gain, trim, smooth, blend] = params;
        let timing = purest::timing(rate, smooth);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let drive = self.gain.gain(&timing, f64::from(gain) * 10.0) * 0.5;
            let pad = self.trim.gain(&timing, f64::from(trim) * 0.9239) * 0.5;
            let wet = self.blend.gain(&timing, f64::from(blend)) * 0.5;
            let output = std::array::from_fn(|i| {
                let x = input[i] * drive;
                let shaped = self.compensation[i].apply(x, clip::soft_saturate(x));
                shaped * pad * wet + input[i] * (1.0 - wet)
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
