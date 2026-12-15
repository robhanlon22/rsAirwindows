//! Cans · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, reverb};

const MODES: Menu = Menu::new(&["StudioA", "StudioB", "StudioC", "StudioD", "StudioE"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Cans",
    "rscans",
    &[
        Parameter::new("Room", 0.5).menu(MODES),
        Parameter::new("Diffuse", 0.5),
        Parameter::new("Damping", 0.5),
        Parameter::new("Crossfd", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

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
