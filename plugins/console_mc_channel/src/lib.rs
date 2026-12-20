//! ConsoleMCChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass,
    console::{Average, m},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct Treble {
    first: Average,
    second: Average,
    last: Average,
}

impl Treble {
    fn process(&mut self, input: [f64; 2], scale: f64, settings: &m::Settings) -> [f64; 2] {
        if scale <= 1.1 {
            return settings.treble(input);
        }
        let mut signal = self.first.push(input);
        if scale > 2.1 {
            signal = self.second.push(signal);
        }
        self.last.push(settings.treble(signal))
    }
}

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    noise: noise::Stereo,
    strip: m::Strip,
    treble: Treble,
    sub: bass::Filter<2>,
}

impl Kernel<6> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let settings = self.strip.prepare(sample_rate, params);
        let scale = math::scale(sample_rate);
        if !left.is_empty() {
            if scale <= 1.1 {
                self.treble = Treble::default();
            } else if scale <= 2.1 {
                self.treble.second = Average::default();
            }
        }
        let trim = 0.0046999 / scale;
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [treble, mid, bass] = self.strip.split(input, ramp, &settings);
            let treble = self.treble.process(treble, scale, &settings);
            let bass = self.sub.subtract(bass, trim);
            let output = self.strip.mix(treble, mid, bass, &settings, sample_rate);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0.5, 0.25, 0., 0.5, 0.5, 0.5]);
}
