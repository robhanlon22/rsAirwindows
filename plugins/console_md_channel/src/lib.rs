//! ConsoleMDChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::m, noise, ramp};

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
struct State {
    noise: noise::Stereo,
    strip: m::Strip,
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

        for (l, r) in left.iter_mut().zip(right) {
            let ramp = ramp::Ramp::END;
            let input = self.noise.high_gain_input(*l, *r);
            let [treble, mid, bass] = self.strip.split(input, ramp, &settings);
            let treble = settings.treble(treble);
            let output = self.strip.mix(treble, mid, bass, &settings, sample_rate);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
