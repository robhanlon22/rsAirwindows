//! Mastering · Airwindows (MIT)
use crate::{
    Descriptor, Kernel, Menu, Parameter,
    mastering::{Settings, Stereo},
};

const MODES: Menu = Menu::new(&["Dark", "TenNines", "TPDFWde", "PaulWde", "NJAD", "Bypass"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo, _>(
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

impl Kernel<6> for Stereo {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(sample_rate, *params, MODES, precision);
        self.process_block(left, right, &settings, std::convert::identity);
    }
}
