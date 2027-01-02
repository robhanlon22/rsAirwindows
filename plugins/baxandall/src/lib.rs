//! Baxandall · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::baxandall::{Shelves, Tone},
    noise,
};

type Clocked = airwindows_dsp::filters::baxandall::NativeShelves<State, 0>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Retraced<Clocked, 3, 0b100>, metadata::METADATA);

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
        self.tone.tune(
            Shelves::decibels(sample_rate, treble, bass, 30.0),
            left.len(),
        );
        let gain = 10.0f64.powf((output * 30.0 - 15.0) / 20.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r).map(|x| (x * gain).sin());
            let frame = self.tone.process(input).map(|x| x.clamp(-1.0, 1.0).asin());
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
