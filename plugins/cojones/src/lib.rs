//! Cojones · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Cojones",
    "rsCojo",
    &[
        Parameter::new("Breathy", 0.5).linear(0.0, 2.0),
        Parameter::new("Cojones", 0.5).linear(0.0, 2.0),
        Parameter::new("Body", 0.5).linear(0.0, 2.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct Channel {
    body: f64,
    differences: [f64; 6],
}

impl Channel {
    fn averages(&mut self, input: f64) -> [f64; 5] {
        self.differences.copy_within(..5, 1);
        self.differences[0] = input - self.body;
        let mut sum = self.differences[0];
        std::array::from_fn(|i| {
            sum += self.differences[i + 1];
            sum / (i + 2) as f64
        })
    }

    fn split(&mut self, input: f64) -> [f64; 3] {
        let averages = self.averages(input);
        // Keep the previous minimum whenever a shorter window reduces the
        // magnitude. Sorting the averages would select a different pair.
        let mut current = self.differences[0];
        let mut previous = current;
        for average in averages.into_iter().rev() {
            if average.abs() < current.abs() {
                previous = current;
                current = average;
            }
        }
        self.body += (previous + current) / 2.0;
        let breath = averages[1];
        [self.body, input - self.body - breath, breath]
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [breathy, cojones, body, output, wet] = params.map(f64::from);
        let gains = [body, cojones, breathy].map(|gain| gain * 2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| {
                let [body, edge, breath] = self.channels[ch].split(dry[ch]);
                (body * gains[0] + edge * gains[1] + breath * gains[2]) * output
            });
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
