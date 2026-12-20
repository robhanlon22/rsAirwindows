//! Baxandall2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::baxandall::{Shelves, Tone},
    noise,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::filters::baxandall::Smoothed<State>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    tone: Tone,
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<2> for State {
    fn direct(input: [f64; 2], params: &[f32; 2]) -> [f64; 2] {
        let [treble, bass] = params.map(f64::from);
        let gain = Shelves::decibels(44_100., treble, bass, 48.).direct();
        input.map(|x| x * gain)
    }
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
        self.tone.tune(
            Shelves::decibels(sample_rate, treble, bass, 48.0),
            left.len(),
        );
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let frame = self.tone.process(input);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
