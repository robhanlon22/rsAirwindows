//! Hypersonic · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::limits;
use airwindows_dsp::{Descriptor, Kernel, Precision};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Hypersonic", "rshypr", &[]);

#[derive(Default)]
struct State(limits::LowpassBank<7>);
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.process(
            precision,
            (25000.0 / rate).min(0.49),
            limits::SEVEN,
            left,
            right,
        );
    }
}
