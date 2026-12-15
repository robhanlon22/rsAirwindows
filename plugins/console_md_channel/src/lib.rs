//! ConsoleMDChannel · Airwindows (MIT)
#![forbid(unsafe_code)]
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console::m, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleMDChannel",
    "rscmce",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("MidFreq", 0.25),
        Parameter::new("MidPeak", 0.0),
        Parameter::new("Bass", 0.5),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    strip: m::Strip,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = self.strip.prepare(sample_rate, params);

        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [treble, mid, bass] = self.strip.split(input, ramp, &settings);
            let treble = settings.treble(treble);
            let output = settings.mix(treble, mid, bass);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
