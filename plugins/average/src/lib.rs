//! Average · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{Fir, Weights},
    math, noise,
    vinyl::weights,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<State, 2, 0b11>;

#[derive(Debug, Default)]
struct State {
    window: Fir<64>,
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
        let [length, wet] = params.map(f64::from);
        let taps = Weights::audio(rate, 44100., weights::<10>(length * 9.0 + 1.0));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let filtered = self.window.process(dry, &taps);
            let average = std::array::from_fn(|ch| {
                // Subtracting the residual retains the original rounding.
                let correction = dry[ch] - filtered[ch];
                dry[ch] - correction
            });
            [*l, *r] = self.noise.output(math::mix(dry, average, wet), precision);
        }
    }
}
