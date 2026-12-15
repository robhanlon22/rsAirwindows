//! Sidepass · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, routing};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Sidepass", "rssidp", &[Parameter::new("Cutoff", 0.0)]);

#[derive(Default)]
struct State(routing::SideFilter);
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.render(
            precision,
            sample_rate,
            params[0],
            left,
            right,
            |side, low| side - low,
        );
    }
}
