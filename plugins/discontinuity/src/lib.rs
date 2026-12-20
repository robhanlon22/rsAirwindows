//! Discontinuity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, propagation};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Serial<State, 1, 44100>;

#[derive(Default)]
struct Channel([propagation::Discontinuity<90, 1>; 3]);

impl Channel {
    fn process(&mut self, input: f64, gain: propagation::Drive) -> f64 {
        let mut signal = (input * gain.gain).clamp(-0.222, 0.222);
        for delay in &mut self.0 {
            signal = delay.process_scaled(signal, gain);
        }
        signal / gain.gain
    }
}

#[derive(Default)]
struct State {
    level: airwindows_dsp::ramp::Control,
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let gain = propagation::Drive::top(params[0], sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let gain = gain.follow(&mut self.level);
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| self.channels[ch].process(dry[ch], gain));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
