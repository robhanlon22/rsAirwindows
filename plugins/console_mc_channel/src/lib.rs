//! ConsoleMCChannel · Airwindows (MIT)
#![forbid(unsafe_code)]
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console::m, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleMCChannel",
    "rscmcc",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("MidFreq", 0.25),
        Parameter::new("MidPeak", 0.0),
        Parameter::new("Bass", 0.5),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

#[derive(Debug, Default)]
struct Treble {
    first: [f64; 2],
    second: [f64; 2],
    last: [f64; 2],
}

impl Treble {
    fn average(previous: &mut [f64; 2], input: [f64; 2]) -> [f64; 2] {
        let last = std::mem::replace(previous, input);
        std::array::from_fn(|i| (input[i] + last[i]) * 0.5)
    }

    fn process(&mut self, input: [f64; 2], scale: f64, settings: &m::Settings) -> [f64; 2] {
        if scale <= 1.1 {
            return settings.treble(input);
        }
        let mut signal = Self::average(&mut self.first, input);
        if scale > 2.1 {
            signal = Self::average(&mut self.second, signal);
        }
        Self::average(&mut self.last, settings.treble(signal))
    }
}

#[derive(Debug, Default)]
struct SubtractSub([f64; 2]);

impl SubtractSub {
    fn process(&mut self, bass: f64, trim: f64) -> f64 {
        let [first, second] = &mut self.0;
        let sub = math::bass_stage(first, bass * trim);
        let sub = math::bass_stage(second, sub);
        bass - sub.clamp(-0.25, 0.25) * 16.0
    }
}

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    strip: m::Strip,
    treble: Treble,
    sub: [SubtractSub; 2],
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = self.strip.prepare(sample_rate, params);
        let scale = math::scale(sample_rate);
        let trim = 0.0046999 / scale;
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [treble, mid, bass] = self.strip.split(input, ramp, &settings);
            let treble = self.treble.process(treble, scale, &settings);
            let bass = std::array::from_fn(|i| self.sub[i].process(bass[i], trim));
            let output = settings.mix(treble, mid, bass);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
