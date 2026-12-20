//! ConsoleMCChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass,
    console::m,
    delay::{Fir, Weights},
    noise, ramp,
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::MinimumRate<State, 6, 96000>,
        6,
        0b101001,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct Treble {
    before: Fir<8>,
    after: Fir<8>,
    first: Weights<8>,
    last: Weights<8>,
    scale: f64,
}

impl Treble {
    fn prepare(&mut self, scale: f64) {
        if scale != self.scale {
            self.scale = scale;
            self.first = Weights::new(scale, [0.25, 0.5, 0.25]);
            self.last = Weights::new(scale, [0.5, 0.5]);
        }
    }
    fn process(&mut self, input: [f64; 2], settings: &m::Settings) -> [f64; 2] {
        let signal = self.before.process(input, &self.first);
        self.after.process(settings.treble(signal), &self.last)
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
        let scale = sample_rate / m::DESIGN_RATE;
        self.treble.prepare(scale);
        let warp = bass::warp(scale);
        for (l, r) in left.iter_mut().zip(right) {
            let ramp = ramp::Ramp::END;
            let input = self.noise.high_gain_input(*l, *r);
            let [treble, mid, bass] = self.strip.split(input, ramp, &settings);
            let treble = self.treble.process(treble, &settings);
            let bass = self.sub.subtract_at(bass, 0.0046999 * m::SUB_SCALE, warp);
            let output = self.strip.mix(treble, mid, bass, &settings, sample_rate);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0.5, 0.25, 0., 0.5, 0.5, 0.5]);
}
