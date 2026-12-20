//! SquareRoot · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    math::{self, Soar},
    noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, soar, output, wet] = params.map(f64::from);
        let input_gain = (input * 2.).powi(2);
        let output_gain = (output * 2.).powi(2);
        let soar = Soar::new(soar);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r].map(noise::flush_tiny);
            let processed = dry.map(|x| soar.match_level(x * input_gain, 1.) * output_gain);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
