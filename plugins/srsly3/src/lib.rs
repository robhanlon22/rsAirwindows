//! Srsly3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    filters::srsly::{Spatial, Tuning},
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug, Default)]
struct State {
    spatial: Spatial,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [center, space, level, q, nonlinear, wet] = params.map(f64::from);
        let tuning = Tuning::new(rate, center, space, q, nonlinear.powf(2.0));

        let mut side_gain = space * 2.0;
        let mid_gain = (center * 2.0 / side_gain.max(1.0)).min(1.0);
        if side_gain > 1.0 {
            side_gain *= side_gain;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let correction = self.spatial.correction(dry, &tuning);
            let mid = (dry[0] + dry[1]) * mid_gain;
            let side = (dry[0] - dry[1]) * side_gain;
            let field = [(mid + side) / 2.0, (mid - side) / 2.0];
            let output = std::array::from_fn(|ch| (field[ch] + correction[ch]) * level);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
