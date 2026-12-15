//! Baxandall2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::baxandall::{Shelves, Tone};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Baxandall2",
    "rsbaxb",
    &[
        Parameter::new("Treble", 0.5).linear(-24.0, 24.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-24.0, 24.0).unit("dB"),
    ],
);

#[derive(Default)]
struct State {
    tone: Tone,
    noise: noise::Stereo,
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
        let [treble, bass] = params.map(f64::from);
        let settings = Shelves::decibels(sample_rate, treble, bass, 48.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.tone.process::<true>(input, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
