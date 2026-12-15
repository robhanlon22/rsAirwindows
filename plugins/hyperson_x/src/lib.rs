//! HypersonX · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::limits;
use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision};

const MODES: Menu = Menu::new(&[
    "Reso A", "Reso B", "Reso C", "Reso D", "Reso E", "Reso F", "Reso G",
]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "HypersonX",
    "rshypx",
    &[Parameter::new("Q", 0.5).menu(MODES)],
);

#[derive(Default)]
struct State(limits::LowpassBank<1>);
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.process(
            precision,
            (25000.0 / rate).min(0.49),
            [limits::SEVEN[MODES.index(params[0])]],
            left,
            right,
        );
    }
}
