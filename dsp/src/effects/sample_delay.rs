//! SampleDelay · Airwindows (MIT)
use crate::{
    delay::{Line, Tap},
    Descriptor, Kernel, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SampleDelay",
    "rssapd",
    &[
        Parameter::new("ms", 0.0).linear(0.0, 100.0).unit("ms"),
        Parameter::new("Samples", 0.0)
            .linear(0.0, 10.0)
            .unit("samples"),
        Parameter::new("Subsamp", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

struct State {
    left: Line,
    right: Line,
}

impl Default for State {
    fn default() -> Self {
        Self {
            left: Line::new(123456789),
            right: Line::new(987654321),
        }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.left.reset(123456789);
        self.right.reset(987654321);
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // Keep both dials fractional. The tap floors only their sum in samples.
        let coarse = f64::from(params[0]) * (4410.0 * crate::math::scale(rate));
        let fine = f64::from(params[1]) * 10.0;
        let tap = Tap::new(
            coarse + fine,
            f64::from(params[2]),
            f64::from(params[3]) * 2.0 - 1.0,
        );
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.process(*l, &tap, precision);
            *r = self.right.process(*r, &tap, precision);
        }
    }
}
