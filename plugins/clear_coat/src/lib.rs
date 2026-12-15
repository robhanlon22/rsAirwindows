//! ClearCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, resample};

use airwindows_dsp::reverb::{
    four::{CoatReflections, Lines},
    render::Average,
};
use std::array;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ClearCoat",
    "rsclco",
    &[
        Parameter::new("Select", 0.5).curve(|x| (x * 16.999).trunc()),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

type Frame = [f64; 2];

#[derive(Default)]
struct State {
    room: CoatReflections,
    interpolation: resample::Interpolator,
    tail: Average,
    noise: noise::Stereo,
    feedback: Lines,
    bass: [[f64; 4]; 2],
}

impl State {
    fn remove_sub_bass(&mut self, input: Frame, rate: f64) -> Frame {
        array::from_fn(|ch| {
            let mut bass = input[ch] * rate;
            for stage in &mut self.bass[ch] {
                bass = math::bass_stage(stage, bass);
            }
            input[ch] - bass.clamp(-0.25, 0.25) * 16.0
        })
    }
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
        let mix = airwindows_dsp::math::WetDry::new(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let (room, feedback) = self.room.delays(dry, self.feedback, 0.04166666666);
                self.feedback = feedback;
                self.interpolation.push(room);
            }
            let mut wet = self.remove_sub_bass(self.interpolation.frame(), sub_rate);
            if period > 1 {
                wet = self.tail.process(wet);
            }
            [*l, *r] = self.noise.output(mix.mix(wet, dry), precision);
        }
    }
}
