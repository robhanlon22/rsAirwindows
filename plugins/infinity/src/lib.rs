//! Infinity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise, ramp::Control, resample::WetClock, reverb::infinity::Network,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    network: Network,
    clock: WetClock,
    mix: Control,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.network.reset();
        self.clock = Default::default();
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
        let moving = self.network.tune(
            WetClock::BASE,
            filter,
            size.powf(2.0) * 90.0 + 10.0,
            damping,
            self.clock.ticks(sample_rate, left.len()),
        );
        if moving {
            self.process::<true>(precision, sample_rate, [left, right], wet);
        } else {
            self.process::<false>(precision, sample_rate, [left, right], wet);
        }
    }
}

impl State {
    fn process<const MOVING: bool>(
        &mut self,
        precision: Precision,
        rate: f64,
        [left, right]: [&mut [f64]; 2],
        target: f64,
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let wet = self.mix.at_rate(target, rate);
            if let Some(dry) = self.clock.input(dry, rate) {
                let input = self.network.filter(dry).map(|x| x * wet * 0.5);
                // Infinity feeds its first group in reverse allpass order.
                let [a, b, c, d] = self.network.diffuse::<MOVING>(input);
                let sends = [d, c, b, a, a, b, c, d];
                let output = self.network.output::<MOVING>(sends, dry, 1.0);
                self.clock.push(output);
            }
            [*l, *r] = self
                .noise
                .output(math::mix(dry, self.clock.smooth(), wet), precision);
        }
    }
}
