//! ADT · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, delay::modulation, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ADT",
    "rsaadt",
    &[
        Parameter::new("Headrm", 0.5).linear(0.0, 2.0),
        Parameter::new("A Delay", 0.5),
        Parameter::new("A Level", 0.5).linear(-1.0, 1.0),
        Parameter::new("B Delay", 0.5),
        Parameter::new("B Level", 0.5).linear(-1.0, 1.0),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
    ],
);

#[derive(Debug)]
struct State {
    line: modulation::ModulatedDelay<4800>,
    offset_a: f64,
    offset_b: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            line: Default::default(),
            offset_a: 9001.0,
            offset_b: 9001.0,
            noise: noise::Stereo::default(),
        }
    }
}

fn drive(input: f64, gain: f64) -> f64 {
    let sample = if gain > 0.0 { input / gain } else { input };
    let sample = sample.clamp(-1.2533141373155, 1.2533141373155);
    let magnitude = sample.abs();
    (sample * magnitude).sin() / if magnitude == 0.0 { 1.0 } else { magnitude }
}

fn approach(delay: &mut f64, target: f64) {
    if (*delay - target).abs() > 1000.0 {
        *delay = target;
    }
    *delay = (*delay * 999.0 + target) / 1000.0;
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.line.reset();
        self.offset_a = 9001.0;
        self.offset_b = 9001.0;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [headroom, a, level_a, b, level_b, output] = params.map(f64::from);
        let gain = headroom * 1.272;
        let output = output * 2.0;
        let targets = [a, b].map(|x| x.powf(4.0) * 4790.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r).map(|x| drive(x, gain));
            approach(&mut self.offset_a, targets[0]);
            approach(&mut self.offset_b, targets[1]);
            self.line.record(input);
            let voices = [
                (self.offset_a, level_a - 0.5),
                (self.offset_b, level_b - 0.5),
            ];
            let mut sum = [0.0; 2];
            for (offset, level) in voices {
                if level != 0.0 {
                    let tap = self.line.tap(offset);
                    for ch in 0..2 {
                        sum[ch] += tap[ch] * level;
                    }
                }
            }
            let frame = std::array::from_fn(|ch| {
                let wet = (input[ch] + sum[ch]).clamp(-1.0, 1.0).asin() * gain;
                if output < 1.0 { wet * output } else { wet }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
