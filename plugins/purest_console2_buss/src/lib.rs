//! PurestConsole2Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    ultrasonic: console::Lowpass,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let cutoff = 30000.0 / rate;
        let filter = cutoff < 0.49999;
        if filter {
            self.ultrasonic.tune(cutoff, 1.618033988749895);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bandlimited = if filter {
                self.ultrasonic.filter(input)
            } else {
                input
            };
            let output = bandlimited.map(console::curve::arcsine);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
