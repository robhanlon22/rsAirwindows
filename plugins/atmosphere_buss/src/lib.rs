//! AtmosphereBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{self, Chase, channel::Atmosphere},
    noise,
};

type Clocked = airwindows_dsp::console::channel::Clocked<State, 1>;
airwindows_dsp::plugin!(stereo, Clocked, metadata::METADATA);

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
