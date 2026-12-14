//! TexturizeMS · Airwindows (MIT)
use crate::texture;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TexturizeMS",
    "rstexu",
    &[
        Parameter::new("BrightM", 0.5),
        Parameter::new("PunchyM", 0.5),
        Parameter::new("DryWetM", 0.5),
        Parameter::new("BrightS", 0.5),
        Parameter::new("PunchyS", 0.5),
        Parameter::new("DryWetS", 0.5),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    mid: texture::Channel,
    side: texture::Channel,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[a, b, c, d, e, f] = params;
        let mid = texture::Settings::new([a, b, c], rate);
        let side = texture::Settings::new([d, e, f], rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let center = self.mid.process(input[0] + input[1], self.noise.left, &mid);
            let width = self
                .side
                .process(input[0] - input[1], self.noise.right, &side);
            let output = [(center + width) / 2.0, (center - width) / 2.0];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
