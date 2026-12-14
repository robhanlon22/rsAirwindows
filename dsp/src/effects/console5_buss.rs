//! Console5Buss · Airwindows (MIT)
use crate::console;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console5Buss", "rsconk", &[Parameter::new("Input", 1.0)]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    delta: [console::Difference; 2],
    gain: console::Chase,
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
        let servo = console::Servo::new(rate);
        self.gain.set(f64::from(params[0]));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let output = std::array::from_fn(|i| {
                self.delta[i].corrected(
                    console::curve::arcsine(input[i] * gain),
                    &servo,
                    crate::clip::sine,
                )
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
