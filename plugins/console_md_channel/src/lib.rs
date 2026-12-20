//! ConsoleMDChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::m, noise};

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
    const GROUP_TICKS: bool = true;

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = self.strip.prepare(sample_rate, params);

        self.strip.frames(
            [left, right],
            &settings,
            sample_rate,
            &mut self.noise,
            precision,
            |treble, bass| (settings.treble(treble), bass),
        );
    }
}
