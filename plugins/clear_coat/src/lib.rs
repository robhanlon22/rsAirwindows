//! ClearCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass, math, noise, resample,
    reverb::{
        four::{CoatReflections, Lines},
        render::Average,
    },
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    room: CoatReflections,
    interpolation: resample::Interpolator,
    tail: Average,
    noise: noise::Stereo,
    feedback: Lines,
    bass: bass::Filter<4>,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.interpolation = Default::default();
        self.tail = Default::default();
        self.noise = Default::default();
        self.feedback = Lines::default();
        self.bass = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        &[preset, mix]: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        let period = self.interpolation.configure(scale);
        self.room.select(preset);
        let sub_rate = 0.001 / scale;
        let mix = math::WetDry::new(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let (room, feedback) = self.room.delays(dry, self.feedback, 0.04166666666);
                self.feedback = feedback;
                self.interpolation.push(room);
            }
            let mut wet = self.bass.subtract(self.interpolation.frame(), sub_rate);
            if period > 1 {
                wet = self.tail.process(wet);
            }
            [*l, *r] = self.noise.output(mix.mix(wet, dry), precision);
        }
    }
}
