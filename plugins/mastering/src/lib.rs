//! Mastering · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Menu, Parameter,
    mastering::{Settings, Stereo},
};

const MODES: Menu = Menu::new(&["Dark", "TenNines", "TPDFWde", "PaulWde", "NJAD", "Bypass"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mastering",
    "rsmast",
    &[
        Parameter::new("Glue", 0.0),
        Parameter::new("Scope", 0.5),
        Parameter::new("Skronk", 0.5),
        Parameter::new("Girth", 0.5),
        Parameter::new("Drive", 0.5),
        Parameter::new("Dither", 1.0).menu(MODES),
    ],
)
.with_latency(1);

#[derive(Default)]
struct State(Stereo);

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(sample_rate, *params, MODES, precision);
        self.0
            .process_block(left, right, &settings, std::convert::identity);
    }
}
