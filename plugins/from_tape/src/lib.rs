//! FromTape · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, bass::Subsonic, math, noise, tape::tone,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "FromTape",
    "rsfrts",
    &[
        Parameter::new("Louder", 0.5).linear(0.0, 2.0),
        Parameter::new("Softer", 0.5),
        Parameter::new("Weight", 0.5),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    bank: usize,
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Channel {
    low: Subsonic,
    mid: [f64; 3],
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [louder, softer, weight, output, wet] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let amount = 0.004 * (1.0 - weight) / scale;
        let cutoff = (1.0 - softer) / scale;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let spread = f64::from(self.noise.left) / noise::UINT_MAX * softer;
            let roll = tone::Roll::new(self.bank, spread, cutoff);
            let frame = std::array::from_fn(|i| {
                let ch = &mut self.channels[i];
                let input = dry[i] * (louder * 2.);
                ch.low.release(input, scale, [&mut ch.mid]);
                let sample = ch.low.remove_variable(input, amount);
                (sample - roll.highs(sample, &mut ch.mid)) * (output * 2.0)
            });
            self.bank = (self.bank + 1) % 3;
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}
