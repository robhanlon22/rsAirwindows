//! Srsly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::srsly::{Spatial, Tuning},
    math, noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = dry.map(f64::sin);
            let correction = self.spatial.correction(input, &tuning);

            let output = std::array::from_fn(|ch| {
                let sample = (input[ch] + correction[ch]) * level;
                sample.clamp(-1.0, 1.0).asin()
            });
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
