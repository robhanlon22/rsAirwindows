//! Mastering2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Menu, Parameter,
    mastering::{Settings, Stereo},
};

const MODES: Menu = Menu::new(&["Dark", "TenNines", "TPDFWde", "PaulWde", "NJAD", "Bypass"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mastering2",
    "rsmasu",
    &[
        Parameter::new("Sidepas", 0.0),
        Parameter::new("Glue", 0.0),
        Parameter::new("Scope", 0.5),
        Parameter::new("Skronk", 0.5),
        Parameter::new("Girth", 0.5),
        Parameter::new("Drive", 0.5),
        Parameter::new("Dither", 1.0).menu(MODES),
    ],
)
.with_latency(1);

#[derive(Debug, Default)]
struct State {
    side: SidePass,
    stereo: Stereo,
}

impl Kernel<7> for State {
    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [sidepass, controls @ ..] = *params;
        let amount =
            f64::from(sidepass).powf(3.0) * (0.1 / airwindows_dsp::math::scale(sample_rate));
        let settings = Settings::new(sample_rate, controls, MODES, precision);
        self.stereo.process_block(left, right, &settings, |frame| {
            self.side.filter(frame, amount)
        });
    }
}

/// Alternate two first-stage low passes, then remove their smoothed bass from the side.
#[derive(Debug, Default)]
struct SidePass {
    first: [f64; 2],
    second: f64,
    next: usize,
}

impl SidePass {
    fn filter(&mut self, [left, right]: [f64; 2], amount: f64) -> [f64; 2] {
        let mid = left + right;
        let side = left - right;
        let first = &mut self.first[self.next];
        *first = *first * (1.0 - amount) + side * amount;
        self.next ^= 1;
        self.second = self.second * (1.0 - amount) + *first * amount;
        let filtered = side - self.second.sin();
        [(mid + filtered) / 2.0, (mid - filtered) / 2.0]
    }
}
