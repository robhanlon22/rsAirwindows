//! NotJustAnotherCD · Airwindows (MIT)
use crate::{
    Descriptor, Kernel,
    quantize::{self, Benford},
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("NotJustAnotherCD", "rsnjac", &[]);

#[derive(Default)]
struct State {
    channels: [Benford; 2],
    noise: crate::noise::Stereo,
}
impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let dry = |x| crate::clip::working_sample(x, precision);
            *l = self.channels[0].shape_legacy(a, dry(a), quantize::CD);
            *r = self.channels[1].shape_legacy(b, dry(b), quantize::CD);
        }
    }
}
