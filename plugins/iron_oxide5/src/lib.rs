//! IronOxide5 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::tape;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "IronOxide5",
    "rsfeob",
    &[
        Parameter::new("Input Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Tape High", 0.562_341_33)
            .curve(|x| x * x * x * x * 148.5 + 1.5)
            .unit("ips"),
        Parameter::new("Tape Low", 0.562_341_33)
            .curve(|x| x * x * x * x * 148.5 + 1.5)
            .unit("ips"),
        Parameter::new("Flutter", 0.5),
        Parameter::new("Noise", 0.5),
        Parameter::new("Output Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Inv/Dry/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    oxide: tape::Oxide,
    flutter: Flutter,
    previous: [f64; 2],
}

struct Flutter {
    history: [[f64; 2]; 31],
    cursor: usize,
    speed: f64,
    target: f64,
    phase: f64,
}

impl Default for Flutter {
    fn default() -> Self {
        Self {
            history: [[0.0; 2]; 31],
            cursor: 0,
            speed: 0.5,
            target: 0.5,
            phase: 0.0,
        }
    }
}

impl Flutter {
    fn read(&mut self, input: [f64; 2], depth: f64, scale: f64, seed: u32) -> [f64; 2] {
        self.history[self.cursor] = input;
        let offset = (1.0 + self.phase.sin()) * depth;
        let fraction = offset.fract();
        let first = (self.cursor + offset.floor() as usize) % 31;
        let second = (first + 1) % 31;
        self.cursor = (self.cursor + 30) % 31;
        let step = 0.006 / scale;
        self.speed = self.target * step + self.speed * (1.0 - step);
        self.phase += self.speed * (0.00581 / scale);
        self.phase += self.phase * (0.0005 * depth / scale);
        if self.phase >= std::f64::consts::TAU {
            self.phase = 0.0;
            self.target = 0.02 + (f64::from(seed) / noise::UINT_MAX) * 0.98;
        }
        std::array::from_fn(|i| {
            self.history[first][i] * (1.0 - fraction) + self.history[second][i] * fraction
        })
    }
}

impl Kernel<7> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, high, low, depth, noise, trim, mix] = params;
        let input_gain = 10_f64.powf((f64::from(drive) * 36.0 - 18.0) / 20.0);
        let output_gain = 10_f64.powf((f64::from(trim) * 36.0 - 18.0) / 20.0);
        let scale = math::scale(rate);
        let ips = tape::inches_per_second(high);
        let response = tape::OxideResponse::new(tape::inches_per_second(low), ips, scale);
        let random = 0.04 + 0.11 / ips.sqrt();
        let depth = f64::from(depth).powf(2.0) * scale;
        let noise = f64::from(noise) * 0.5;
        let wet = f64::from(mix) * 2.0 - 1.0;
        let dry = 1.0 - wet.max(0.0);

        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let delayed = self.flutter.read(input, depth, scale, self.noise.left);
            let driven = self.oxide.process(delayed, input_gain, &response);
            let blur =
                (0.55 + random + f64::from(self.noise.right) / noise::UINT_MAX * random) * noise;
            let output = std::array::from_fn(|i| {
                let blurred = driven[i] * (1.0 - blur) + self.previous[i] * blur;
                let processed = blurred * output_gain * wet;
                let direct = input[i] * dry;
                if direct != 0.0 {
                    processed + direct
                } else {
                    processed
                }
            });
            self.previous = input;
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
