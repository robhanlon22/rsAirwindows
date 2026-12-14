//! Highpass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Highpass",
    "rshpas",
    &[
        Parameter::new("Highpass", 0.0),
        Parameter::new("Loose/Tight", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use crate::adaptive_cut::{Filter, Settings};

#[derive(Default)]
struct State(Filter);

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[frequency, tightness, wet] = params;
        let frequency = f64::from(frequency);
        let cutoff = frequency.powf(3.0) / crate::math::scale(rate);
        let settings = Settings::new(cutoff, tightness, wet);
        self.0
            .process(precision, settings, left, right, |input, low| input - low);
    }
}
