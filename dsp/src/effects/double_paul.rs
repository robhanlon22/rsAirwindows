//! DoublePaul · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("DoublePaul", "rsdbpa", &[]);

#[derive(Default)]
struct State(crate::dither::Taps);
impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The low coefficients are summed first, in the original tap order.
        self.0.render(left, right, |b| {
            b[0] * 0.061 - b[1] * 0.11 + b[8] * 0.126 - b[7] * 0.23 + b[2] * 0.25 - b[3] * 0.43
                + b[6] * 0.5
                - b[5]
                + b[4]
        });
    }
}
