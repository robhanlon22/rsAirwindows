//! AtmosphereBuss · Airwindows (MIT)
use crate::console::{channel::Atmosphere, Chase};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("AtmosphereBuss", "rsatbs", &[Parameter::new("Input", 1.0)]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    gain: Chase,
    history: [Atmosphere; 2],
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
        self.gain.set(f64::from(params[0]));
        let thresholds = Atmosphere::thresholds(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let output = std::array::from_fn(|i| {
                let dry = input[i] * gain;
                crate::console::curve::arcsine(self.history[i].constrain(dry, dry, &thresholds))
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
