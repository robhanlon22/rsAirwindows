//! Infinity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, reverb::infinity::Network};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    network: Network,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.network.reset();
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
            sample_rate,
            filter,
            size.powf(2.0) * 90.0 + 10.0,
            damping,
            left.len(),
        );
        if moving {
            self.process::<true>(precision, left, right, wet);
        } else {
            self.process::<false>(precision, left, right, wet);
        }
    }
}

impl State {
    fn process<const MOVING: bool>(
        &mut self,
        precision: Precision,
        left: &mut [f64],
        right: &mut [f64],
        wet: f64,
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = self.network.filter(dry).map(|x| x * wet * 0.5);
            // Infinity feeds its first group in reverse allpass order.
            let [a, b, c, d] = self.network.diffuse::<MOVING>(input);
            let sends = [d, c, b, a, a, b, c, d];
            let output = self.network.output::<MOVING>(sends, dry, 1.0);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
