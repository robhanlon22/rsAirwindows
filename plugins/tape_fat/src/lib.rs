//! TapeFat · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeFat",
    "rstayp",
    &[
        Parameter::new("Lean/Ft", 1.0).linear(-1.0, 1.0),
        Parameter::new("Depth", 0.0)
            .curve(|x| (x * 29.0 + 3.0).floor())
            .unit("taps"),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    taps: tape::Fatness,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [tone, depth] = params.map(f64::from);
        let balance = tone * 2.0 - 1.0;
        let taps = (depth * 29.0 + 3.0).floor() as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = self.taps.process(input, balance, taps);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
