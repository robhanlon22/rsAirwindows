//! ConsoleMCChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, bass, console::m, math, noise, ramp};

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
struct State {
    noise: noise::Stereo,
    strip: m::Strip,
    treble: Treble,
    sub: bass::Filter<2>,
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
            let bass = self.sub.subtract(bass, trim);
            let output = settings.mix(treble, mid, bass);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
