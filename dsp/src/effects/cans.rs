//! Cans · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["StudioA", "StudioB", "StudioC", "StudioD", "StudioE"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
struct State(crate::reverb::four::Headphones);

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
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
