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
        // Keep the ultrasonic stages current. Bring each one in
        // progressively as more bandwidth becomes available.
        let first = (scale - 1.).clamp(0., 1.);
        let second = ((scale - 2.) * 0.5).clamp(0., 1.);
        let signal = math::mix(input, self.first.push(input), first);
        let signal = math::mix(signal, self.second.push(signal), second);
        let signal = settings.treble(signal);
        math::mix(signal, self.last.push(signal), first)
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
        let warp = bass::warp(scale);
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [treble, mid, bass] = self.strip.split(input, ramp, &settings);
            let treble = self.treble.process(treble, scale, &settings);
            let bass = self.sub.subtract_at(bass, 0.0046999, warp);
            let output = self.strip.mix(treble, mid, bass, &settings, sample_rate);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0.5, 0.25, 0., 0.5, 0.5, 0.5]);
}
