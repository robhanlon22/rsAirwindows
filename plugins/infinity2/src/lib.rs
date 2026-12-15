//! Infinity2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise, reverb::infinity::Network,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Infinity2",
    "rsinfj",
    &[
        Parameter::new("Filter", 1.0),
        Parameter::new("Size", 0.5),
        Parameter::new("Damping", 0.0),
        Parameter::new("Allpass", 1.0),
        Parameter::new("Feedback", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    network: Network,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.network.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [filter, size, damping, allpass, feedback, wet] = params.map(f64::from);
        self.network
            .tune(sample_rate, filter, size.powf(2.0) * 99.0 + 1.0);
        let damping = damping.powf(2.0) * 0.5;
        let feedback = 1.0 - (1.0 - feedback).powf(4.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = self.network.filter(dry);
            // The raw mix takes the original input before the low-pass filter.
            let [a, b, c, d] = self
                .network
                .diffuse(input)
                .map(|tap| math::mix(dry, tap, allpass));
            let sends = [a, b, c, d, a, b, c, d];
            let output = self.network.output(sends, dry, feedback, [damping; 8]);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
