//! PurestConsole4 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::purest;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestConsole4",
    "rspc4a",
    &[
        Parameter::new("Cha/Bus", 0.0).unit("mode"),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    strips: [purest::Strip; 2],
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
        let &[mode, smooth, pan, fader] = params;
        let timing = purest::timing(rate, smooth);
        let target = purest::pan(f64::from(fader), pan);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                self.strips[i].process(input[i], f64::from(mode), &timing, target[i])
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
