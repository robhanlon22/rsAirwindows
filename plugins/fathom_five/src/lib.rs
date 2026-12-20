//! FathomFive · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    bass::resonance::{Octave, discharge, lowpass},
    math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4>, metadata::METADATA);

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    octave: Octave,
    root: f64,
    bump: f64,
    output: [f64; 2],
}

impl Channel {
    fn generate(&mut self, input: f64, frequency: f64, root: f64, sub: f64) -> f64 {
        self.octave.track(input);
        let low = lowpass(&mut self.root, input, frequency);
        let octave = self.octave.rectify(low);
        self.bump += (octave * sub + input * root) * frequency;
        math::cubic_feedback(&mut self.bump, frequency);
        self.bump = discharge(self.bump, frequency / 320.);
        let mut signal = self.bump * (0.01 / frequency + 1.0);
        for stage in &mut self.output {
            signal = lowpass(stage, signal, frequency);
        }
        signal
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [root, sub, frequency, mix] = params.map(f64::from);
        let frequency = 0.01 + frequency.powf(4.0) / rate * 32000.0;
        let wet = (mix * 2.0).min(1.0);
        let dry = (2.0 - mix * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            [*l, *r] = std::array::from_fn(|i| {
                input[i] * dry + self.channels[i].generate(input[i], frequency, root, sub) * wet
            });
        }
    }
}
