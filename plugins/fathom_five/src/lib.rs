//! FathomFive · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "FathomFive",
    "rsfatm",
    &[
        Parameter::new("Root Note", 1.0),
        Parameter::new("SubOctave", 0.0),
        Parameter::new("Frequency", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    was_negative: bool,
    octave: bool,
    root: f64,
    bump: f64,
    output: [f64; 2],
}

impl Channel {
    fn generate(&mut self, input: f64, frequency: f64, root: f64, sub: f64) -> f64 {
        if input > 0.0 && self.was_negative {
            self.octave = !self.octave;
        }
        self.was_negative = input <= 0.0;
        self.root = self.root * (1.0 - frequency) + input * frequency;
        let octave = if self.octave {
            self.root.abs()
        } else {
            -self.root.abs()
        };
        self.bump += (octave * sub + input * root) * frequency;
        math::cubic_feedback(&mut self.bump, frequency);
        let dc = frequency / 320.0;
        self.bump += if self.bump > 0.0 { -dc } else { dc };
        let mut signal = self.bump * (0.01 / frequency + 1.0);
        for stage in &mut self.output {
            *stage = *stage * (1.0 - frequency) + signal * frequency;
            signal = *stage;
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
