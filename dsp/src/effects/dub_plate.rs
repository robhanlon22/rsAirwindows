//! DubPlate · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("DubPlate", "rsdplt", &[]);

use crate::groove::{Cutter, Settings};

#[derive(Default)]
struct State {
    cutter: Cutter,
    noise: crate::noise::Stereo,
}
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = crate::math::scale(rate);
        let range = 0.1 / scale;
        let settings = Settings {
            side: 0.287496 * range,
            mid: 0.20123 * range,
            slew: [0.15 / scale, 0.127 / scale],
            blend: [0.414, 0.586],
        };
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.cutter.process(input, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
