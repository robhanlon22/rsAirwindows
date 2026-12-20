//! Weight · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::holt::FixedDepth, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 2, airwindows_dsp::resample::Unity, 44100>,
        2,
    >,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    forecast: FixedDepth<8>,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, weight] = params.map(f64::from);
        let target = (frequency + 0.53) * 0.2 / math::scale(rate).sqrt();
        self.forecast.tune(target, weight * 0.05 + 0.2);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let low = self.forecast.process(input);
            let frame = std::array::from_fn(|i| low[i] * weight + input[i]);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
