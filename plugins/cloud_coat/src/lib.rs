//! CloudCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math, noise, resample,
    reverb::{
        four::{CoatReflections, Lines},
        render::Average,
    },
};
use std::array;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

type Frame = [f64; 2];

#[derive(Default)]
struct State {
    room: CoatReflections,
    interpolation: resample::Interpolator,
    tail: Average,
    noise: noise::Stereo,
    feedback: Lines,
    previous: Lines,
}

impl State {
    fn reflect(&mut self, input: Frame, sustain: f64) -> Frame {
        // Each lane's feedback gain follows its neighbor around the row.
        let sends = self
            .feedback
            .map(|row| array::from_fn(|i| row[i] * (sustain * row[(i + 1) % 4].sin().abs())));
        let (output, returns) = self.room.allpasses(input, sends);
        self.feedback =
            array::from_fn(|ch| array::from_fn(|i| (returns[ch][i] + self.previous[ch][i]) * 0.5));
        self.previous = returns;
        output
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.interpolation = Default::default();
        self.tail = Default::default();
        self.noise = Default::default();
        self.feedback = Lines::default();
        self.previous = Lines::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        &[preset, sustain, mix]: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let period = self.interpolation.configure(math::scale(sample_rate));
        self.room.select(preset);
        let depth = 1.0 - (1.0 - f64::from(sustain)).powf(2.0);
        let sustain = depth * 0.086;
        let trim = 1.1 - depth;
        let gain = trim.sqrt();
        let mix = airwindows_dsp::math::WetDry::new(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let output = self.reflect(dry.map(|sample| sample / trim), sustain);
                self.interpolation.push(output);
            }
            let mut wet = self.interpolation.frame();
            if period > 1 {
                wet = self.tail.process(wet);
            }
            [*l, *r] = self
                .noise
                .output(mix.mix(wet.map(|sample| sample * gain), dry), precision);
        }
    }
}
