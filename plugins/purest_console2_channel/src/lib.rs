//! PurestConsole2Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console;
use airwindows_dsp::{Descriptor, Kernel, Precision, clip, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestConsole2Channel", "rspcoe", &[]);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    ultrasonic: console::Lowpass,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let cutoff = 30000.0 / rate;
        let filter = cutoff < 0.49999;
        if filter {
            self.ultrasonic.tune(cutoff, 0.6180339887498949);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bandlimited = if filter {
                self.ultrasonic.filter(input)
            } else {
                input
            };
            let output = bandlimited.map(clip::sine);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
