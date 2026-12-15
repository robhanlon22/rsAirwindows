//! Flipity · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision};

const MODES: Menu = Menu::new(&[
    "Dry", "Flip L", "Flip R", "Flip LR", "Swap LR", "Swip L", "Swip R", "Swip LR",
]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Flipity",
    "rsfpty",
    &[Parameter::new("Flipity", 0.0).menu(MODES)],
);

#[derive(Debug, Default)]
struct State;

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
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_flipity] = params;
        let flipity = MODES.index(control_flipity);
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = route(flipity, *l, *r);
        }
    }
}
