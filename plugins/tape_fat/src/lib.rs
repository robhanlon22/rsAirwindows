//! TapeFat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, tape::fatness};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Calibrated<State, 2, airwindows_dsp::resample::Linear<0, true>>,
    2,
    0b1,
>;

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    filter: fatness::Filter,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[balance, depth] = params;
        let tone = fatness::Settings::new(balance, depth);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let output = self.filter.process(input, tone);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
