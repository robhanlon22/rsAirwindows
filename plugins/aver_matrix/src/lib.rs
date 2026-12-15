//! AverMatrix · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "AverMatrix",
    "rsavrm",
    &[
        Parameter::new("Average", 0.0)
            .linear(1.0, 10.0)
            .unit("taps"),
        Parameter::new("Depth", 0.0).linear(1.0, 10.0).unit("poles"),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

struct Taps {
    weights: [f64; 10],
    count: usize,
}

impl Taps {
    fn new(length: f64) -> Self {
        let weights = std::array::from_fn(|i| (length - i as f64).clamp(0.0, 1.0) / length);
        Self {
            weights,
            count: length.ceil() as usize,
        }
    }
}

#[derive(Default)]
struct Channel([[f64; 11]; 11]);
impl Channel {
    fn process(&mut self, mut input: f64, taps: &Taps, depth: f64) -> f64 {
        let mut previous = 0.0;
        for history in &mut self.0[..=depth as usize] {
            history.copy_within(..=taps.count.min(9), 1);
            history[0] = input;
            previous = input;
            input = 0.0;
            for (&sample, weight) in history.iter().zip(&taps.weights[..taps.count]) {
                input += sample * weight;
            }
        }
        let fraction = depth - depth.floor();
        previous * (1.0 - fraction) + input * fraction
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [average, depth, mix] = params.map(f64::from);
        let taps = Taps::new(average * 9.0 + 1.0);
        let depth = depth * 9.0 + 1.0;
        let wet = mix * 2.0 - 1.0;
        let dry = (1.0 - wet).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                self.channels[ch].process(input[ch], &taps, depth) * wet + input[ch] * dry
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
