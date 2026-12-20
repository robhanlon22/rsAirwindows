//! DubPlate2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

// The interleaved nonlinear shelves and both cutter limits share a design interval.
type Clocked = airwindows_dsp::filters::baxandall::Cutter<State>;
type Processor = airwindows_dsp::ramp::Retraced<Clocked, 3, 1>;
airwindows_dsp::plugin!(stereo, Processor, metadata::METADATA);

use airwindows_dsp::{
    filters::baxandall::{Shelves, Tone},
    groove::{Cutter, Settings},
};
use std::f64::consts::FRAC_PI_2;

#[derive(Default)]
struct State {
    tone: Tone,
    cutter: Cutter,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, treble, bass] = params.map(f64::from);
        let gain = (input * 2.0).powf(2.0);
        self.tone
            .tune(Shelves::quadratic(rate, treble, bass), left.len());
        let settings = Settings::new(rate, 0.01862, 0.01102, [0.1442, 0.0274], [0.5; 2]);
        for (l, r) in left.iter_mut().zip(right) {
            let encoded = self
                .noise
                .high_gain_input(*l, *r)
                .map(|x| (x * gain).clamp(-FRAC_PI_2, FRAC_PI_2).sin());
            let decoded = self
                .tone
                .process(encoded)
                .map(|x| x.clamp(-0.99999, 0.99999).asin());
            let frame = self.cutter.process(decoded, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
