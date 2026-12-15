//! UltrasonicMed · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::filters::limits;
use airwindows_dsp::{Descriptor, Kernel, Precision};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("UltrasonicMed", "rsultt", &[]);

#[derive(Default)]
struct State(limits::Cut<2>);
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
            rate,
            if rate < 88000.0 {
                [21000.0, 20000.0]
            } else {
                [24000.0, 22000.0]
            },
            [limits::FIVE[2]; 2],
            left,
            right,
        );
    }
}
