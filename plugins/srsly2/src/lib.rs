//! Srsly2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, clip,
    filters::srsly::{Spatial, Tuning},
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Srsly2",
    "rssrsm",
    &[
        Parameter::new("Center", 0.5),
        Parameter::new("Space", 0.5),
        Parameter::new("Level", 1.0),
        Parameter::new("Q", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    spatial: Spatial,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [center, space, level, q, wet] = params.map(f64::from);
        let tuning = Tuning::new(rate, center, space, q, 0.0);

        let side_gain = space * 2.0;
        let mid_gain = (center * 2.0 / side_gain.max(1.0)).min(1.0);

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = dry.map(f64::sin);
            let correction = self.spatial.correction(input, &tuning);
            let mid = (input[0] + input[1]) * mid_gain;
            let side = (input[0] - input[1]) * side_gain;
            let side = clip::sine(side) * side_gain;
            let field = [(mid + side) / 2.0, (mid - side) / 2.0];
            let output = std::array::from_fn(|ch| {
                let sample = (field[ch] + correction[ch]) * level;
                sample.clamp(-1.0, 1.0).asin()
            });
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
