//! TripleSpread · Airwindows (MIT)
use crate::pitch::{Shifter, Tuning};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TripleSpread",
    "rstrsp",
    &[
        Parameter::new("Spread", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tighten", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

#[derive(Default)]
struct State(Shifter);
impl Kernel<3> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[spread, tightness, mix] = params;
        let speed = (f64::from(spread) * 2.0 - 1.0) * 0.041666666666667;
        let tuning = Tuning {
            speeds: [speed, -speed],
            tightness,
            feedback: 0.0,
            wet: f64::from(mix),
        };
        self.0.render(precision, tuning, left, right);
    }
}
