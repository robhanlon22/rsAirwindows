//! Texturize · Airwindows (MIT)
use crate::texture;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Texturize",
    "rstext",
    &[
        Parameter::new("Bright", 0.5),
        Parameter::new("Punchy", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    left: texture::Channel,
    right: texture::Channel,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = texture::Settings::new(*params, rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = [
                self.left.process(input[0], self.noise.left, &settings),
                self.right.process(input[1], self.noise.right, &settings),
            ];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
