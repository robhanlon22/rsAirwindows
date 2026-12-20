//! AtmosphereBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::console::channel;

airwindows_dsp::plugin!(stereo, channel::Fader<State>, metadata::METADATA);

#[derive(Default)]
struct State {
    history: [channel::Atmosphere; 2],
}

impl channel::Strip for State {
    const POLARITY: f64 = 1.;
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let thresholds = channel::Atmosphere::thresholds(44100.);
        std::array::from_fn(|i| {
            let dry = input[i];
            airwindows_dsp::console::curve::arcsine(self.history[i].constrain(
                dry,
                dry,
                &thresholds,
            ))
        })
    }
}
