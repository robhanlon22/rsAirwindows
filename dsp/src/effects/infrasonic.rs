//! Infrasonic · Airwindows (MIT)
use crate::filters::limits;
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Infrasonic", "rsinfr", &[]);

#[derive(Default)]
struct State(limits::Cut<5, true>);
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0
            .process(precision, rate, [20.0; 5], limits::FIVE, left, right);
    }
}
