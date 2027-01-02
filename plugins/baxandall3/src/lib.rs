//! Baxandall3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::baxandall::{Shelves, Tone},
    noise,
};

type Clocked = airwindows_dsp::filters::baxandall::NativeShelves<State, 1>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Retraced<Clocked, 3, 0b001>, metadata::METADATA);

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
        use std::f64::consts::FRAC_PI_2;
        let [input, treble, bass] = params.map(f64::from);
        let gain = (input * 2.0).powf(2.0);
        self.tone
            .tune(Shelves::quadratic(sample_rate, treble, bass), left.len());
        for (l, r) in left.iter_mut().zip(right) {
            let input = self
                .noise
                .high_gain_input(*l, *r)
                .map(|x| (x * gain).clamp(-FRAC_PI_2, FRAC_PI_2).sin());
            let frame = self
                .tone
                .process(input)
                .map(|x| x.clamp(-0.99999, 0.99999).asin());
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
