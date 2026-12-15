//! ButterComp2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, linked::butter, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ButterComp2",
    "rsbtcq",
    &[
        Parameter::new("Compress", 0.0),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    channels: [butter::Channel<2>; 2],
    bank: usize,
    previous: [f64; 2],
    residue: [i32; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            channels: Default::default(),
            bank: 0,
            previous: [0.0; 2],
            residue: [0, 850010],
            noise: Default::default(),
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[compress, output, wet] = params;
        let settings = butter::Settings::new(compress, math::scale(sample_rate));
        let level = f64::from(output) * 2.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [
                noise::residue(*l, &mut self.residue[0]),
                noise::residue(*r, &mut self.residue[1]),
            ];
            let frame = std::array::from_fn(|i| {
                self.channels[i].adaptive(dry[i], &settings, self.bank, self.previous[i]) * level
            });
            self.bank ^= 1;
            // The detector listens after the mix, before dither.
            self.previous = math::mix(dry, frame, f64::from(wet));
            [*l, *r] = self.noise.output(self.previous, precision);
        }
    }
}
