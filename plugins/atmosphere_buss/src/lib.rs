//! AtmosphereBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::{Chase, channel::Atmosphere};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("AtmosphereBuss", "rsatbs", &[Parameter::new("Input", 1.0)]);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    gain: Chase,
    history: [Atmosphere; 2],
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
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
                console::curve::arcsine(self.history[i].constrain(dry, dry, &thresholds))
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
