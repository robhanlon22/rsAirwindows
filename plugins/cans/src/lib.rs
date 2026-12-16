//! Cans · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, reverb};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State(reverb::four::Headphones);

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[room, diffuse, damping, crossfeed, wet] = params;
        let settings = [diffuse, damping, crossfeed, wet].map(f64::from);
        self.0
            .render(precision, rate, MODES.index(room), settings, left, right);
    }
}
