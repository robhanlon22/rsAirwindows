//! Average · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Precision,
    delay::{Fir, Weights},
    math, noise, ramp,
    vinyl::weights,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = ramp::Continuous<ramp::Batched<State>, 2, 0b11>;

#[derive(Debug, Default)]
struct State {
    window: Fir<64>,
    noise: noise::Stereo,
}

impl ramp::Segments<2> for State {
    fn accepts_curve(rate: f64) -> bool {
        (rate / 44100.).fract() != 0.
    }
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 2>>,
    ) {
        let mut project = Weights::audio_curve(rate, 44100., segments.len());
        for (params, left, right) in segments {
            let [length, wet] = params.map(f64::from);
            let taps = project(weights::<10>(length * 9.0 + 1.0));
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
}
