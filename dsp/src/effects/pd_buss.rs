//! PDBuss · Airwindows (MIT)
use crate::console;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PDBuss",
    "rspdbu",
    &[Parameter::new("Gain", 1.0), Parameter::new("Drive", 1.0)],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    gain: console::Chase,
    drive: [console::Drive; 2],
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, intensity] = params.map(f64::from);
        self.gain.set(gain);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let dry = input.map(|x| console::curve::arcsine(x * gain));
            let output = std::array::from_fn(|i| self.drive[i].blend(dry[i], intensity));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
