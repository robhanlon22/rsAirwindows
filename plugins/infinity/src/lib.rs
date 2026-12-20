//! Infinity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise, ramp::Control, resample::WetClock, reverb::infinity::Network,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 4, airwindows_dsp::resample::Linear<3>>;

#[derive(Debug, Default)]
struct State {
    network: Network,
    mix: Control,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.network.reset();
        self.mix = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [filter, damping, size, wet] = params.map(f64::from);
        let damping = damping.powf(2.0) * 0.5;
        let damping = [damping, 0.0, 0.0, 0.0, damping, 0.0, 0.0, 0.0];
        self.network.tune(
            WetClock::BASE,
            filter,
            size.powf(2.0) * 90.0 + 10.0,
            damping,
            left.len(),
        );
        self.process(precision, sample_rate, [left, right], wet);
    }
}

impl State {
    fn process(
        &mut self,
        precision: Precision,
        rate: f64,
        [left, right]: [&mut [f64]; 2],
        target: f64,
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let wet = self.mix.at_rate(target, rate);
            let input = self.network.filter(dry).map(|x| x * wet * 0.5);
            // Infinity feeds its first group in reverse allpass order.
            let [a, b, c, d] = self.network.diffuse(input);
            let sends = [d, c, b, a, a, b, c, d];
            let output = self.network.output(sends, dry, 1.0);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
