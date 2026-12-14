//! UltrasonicMed · Airwindows (MIT)
use crate::filters::limits;
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("UltrasonicMed", "rsultt", &[]);

#[derive(Default)]
struct State(limits::Cut<2>);
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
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
