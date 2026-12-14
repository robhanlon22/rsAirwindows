//! UltrasonX · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Reso A", "Reso B", "Reso C", "Reso D", "Reso E"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "UltrasonX",
    "rsultx",
    &[Parameter::new("Q", 0.5).menu(MODES)],
);

#[derive(Default)]
struct State {
    filter: crate::biquad::Stereo,
    noise: crate::noise::Stereo,
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.filter.freq = 21000.0 / rate;
        self.filter.reso = crate::filters::limits::FIVE[4 - MODES.index(params[0])];
        self.filter.tune_lowpass();
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            [*l, *r] = self
                .noise
                .output([self.filter.left(a), self.filter.right(b)], precision);
        }
    }
}
