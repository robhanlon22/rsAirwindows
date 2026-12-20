//! CloudCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise, resample,
    reverb::four::{CoatReflections, Lines},
};
use std::array;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Frame = [f64; 2];

#[derive(Default)]
struct State {
    room: CoatReflections,
    monitor: resample::WetClock,
    mix: airwindows_dsp::ramp::Controls<2>,
    intensity: airwindows_dsp::ramp::Controls<2>,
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
        self.monitor = Default::default();
        self.mix = Default::default();
        self.intensity = Default::default();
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
        let depth = 1.0 - (1.0 - f64::from(sustain)).powf(2.0);
        let sustain = depth * 0.086;
        let trim = 1.1 - depth;
        let mix = math::WetDry::new(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (change, level) = self.room.select(preset, sample_rate);
            if change {
                self.monitor = Default::default();
                self.feedback = Lines::default();
                self.previous = Lines::default();
            }
            let [trim, sustain] = self.intensity.follow([trim, sustain], sample_rate);
            if let Some(sample) = self.monitor.input(dry, sample_rate) {
                let output = self.reflect(sample.map(|x| x / trim), sustain);
                self.monitor.push(output);
            }
            let wet = self.monitor.smooth().map(|x| x * trim.sqrt() * level);
            let mixed = mix.ramped(&mut self.mix, sample_rate).mix(wet, dry);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
