//! ClearCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass, noise,
    reverb::four::{CoatReflections, Lines},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 2, airwindows_dsp::resample::Linear<1, true>>;

#[derive(Default)]
struct State {
    room: CoatReflections,

    noise: noise::Stereo,
    feedback: Lines,
    bass: bass::Filter<4>,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.noise = Default::default();
        self.feedback = Lines::default();
        self.bass = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        &[preset, _]: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let sample = self.noise.high_gain_input(*l, *r);
            let (change, level) = self.room.select(preset, sample_rate);
            if change {
                self.feedback = Lines::default();
                self.bass = Default::default();
            }
            let (room, feedback) = self.room.delays(sample, self.feedback, 0.04166666666);
            self.feedback = feedback;
            let mixed = self.bass.subtract(room, 0.001).map(|x| x * level);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
