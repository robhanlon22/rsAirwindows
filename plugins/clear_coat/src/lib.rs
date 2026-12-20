//! ClearCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass, math, noise, resample,
    reverb::four::{CoatReflections, Lines},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    room: CoatReflections,
    monitor: resample::WetClock,
    mix: airwindows_dsp::ramp::Controls<2>,

    noise: noise::Stereo,
    feedback: Lines,
    bass: bass::Filter<4>,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.monitor = Default::default();
        self.mix = Default::default();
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
        let mix = math::WetDry::new(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (change, level) = self.room.select(preset, sample_rate);
            if change {
                self.monitor = Default::default();
                self.feedback = Lines::default();
                self.bass = Default::default();
            }
            if let Some(sample) = self.monitor.input(dry, sample_rate) {
                let (room, feedback) = self.room.delays(sample, self.feedback, 0.04166666666);
                self.feedback = feedback;
                self.monitor.push(self.bass.subtract(room, 0.001));
            }
            let wet = self.monitor.smooth().map(|x| x * level);
            let mixed = mix.ramped(&mut self.mix, sample_rate).mix(wet, dry);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
