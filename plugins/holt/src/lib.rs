//! Holt · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::curve, filters::holt::Cascade, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Wet<State, 5, 4, 44100>,
        5,
        0b11111,
        airwindows_dsp::filters::drive::Cutoff<0, true>,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    forecast: Cascade<4>,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, resonance, poles, output, wet] = params.map(f64::from);
        self.forecast
            .tune(frequency, resonance, poles, 1e-05, [left, right]);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = self
                .forecast
                .process(dry)
                .map(|x| curve::spiral((x * output).clamp(-1.2533141373155, 1.2533141373155)));
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
