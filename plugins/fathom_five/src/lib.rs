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
    clock: airwindows_dsp::resample::Parallel<[f64; 4]>,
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
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            clock: airwindows_dsp::resample::Parallel::prepared(c),
            channels: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.clock.reset();
        self.channels = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [root, sub, frequency, mix] = params.map(f64::from);
        let frequency = 0.01 + frequency.powf(4.0) / 44100. * 32000.0;
        let wet = (mix * 2.0).min(1.0);
        let dry = (2.0 - mix * 2.0).min(1.0);
        self.clock.start_at_zero(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            let direct = self.noise.input(*l, *r).map(|x| x * dry);
            if let Some(([a, b], [root, sub, freq, mix])) =
                self.clock.capture(raw, direct, [root, sub, frequency, wet])
            {
                let input = self.noise.input(a, b);
                let [l, r] = self.clock.divider_input([a, b]);
                let trigger = self.noise.input(l, r);
                self.clock.push(std::array::from_fn(|i| {
                    let channel = &mut self.channels[i];
                    channel.octave.track(trigger[i]);
                    channel.generate(input[i], freq, root, sub) * mix
                }));
            }
            let (bass, direct) = self.clock.frame();
            [*l, *r] = std::array::from_fn(|i| direct[i] + bass[i]);
        }
    }
}
