//! Baxandall · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::baxandall::{Shelves, Tone};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Baxandall",
    "rsbaxa",
    &[
        Parameter::new("Treble", 0.5).linear(-15.0, 15.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-15.0, 15.0).unit("dB"),
        Parameter::new("Output", 0.5).linear(-15.0, 15.0).unit("dB"),
    ],
);

#[derive(Default)]
struct State {
    tone: Tone,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, bass, output] = params.map(f64::from);
        let settings = Shelves::decibels(sample_rate, treble, bass, 30.0);
        let gain = 10.0f64.powf((output * 30.0 - 15.0) / 20.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r).map(|x| (x * gain).sin());
            let frame = self
                .tone
                .process::<false>(input, &settings)
                .map(|x| x.clamp(-1.0, 1.0).asin());
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
