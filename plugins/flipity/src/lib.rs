//! Flipity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State(airwindows_dsp::ramp::Crossfade<usize>);

fn route(mode: usize, l: f64, r: f64) -> [f64; 2] {
    let [a, b] = if mode & 4 != 0 { [r, l] } else { [l, r] };
    [
        if mode & 1 != 0 { -a } else { a },
        if mode & 2 != 0 { -b } else { b },
    ]
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_flipity] = params;
        let flipity = MODES.index(control_flipity);
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = self
                .0
                .render(flipity, sample_rate, |mode| route(mode, *l, *r));
        }
    }
}
