//! ChimeyGuitar2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::guitar;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChimeyGuitar2",
    "rscgts",
    &[
        Parameter::new("Compres", 0.6),
        Parameter::new("Presnce", 0.8),
        Parameter::new("High", 0.7),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.7),
        Parameter::new("Sub", 0.4),
        Parameter::new("HSpeakr", 0.8),
        Parameter::new("LSpeakr", 0.4),
        Parameter::new("Speed", 0.8),
        Parameter::new("Output", 0.8),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    eq: guitar::Stack<9>,
    speaker: [guitar::Speaker; 2],
    compressor: [Compressor; 2],
}

struct Compressor {
    gain: f64,
    speed: f64,
}

impl Default for Compressor {
    fn default() -> Self {
        Self {
            gain: 1.0,
            speed: 100.0,
        }
    }
}

impl Compressor {
    fn process(&mut self, mut sample: f64, threshold: f64, target: f64) -> f64 {
        sample *= self.gain / threshold;
        if f64::abs(sample) > threshold {
            self.gain *= self.speed;
            if threshold / f64::abs(sample) < threshold {
                self.gain += threshold * f64::abs(sample);
            } else {
                self.gain -= threshold / f64::abs(sample);
            }
            self.gain /= self.speed;
        } else {
            self.gain *= self.speed * self.speed;
            self.gain += 1.1 + threshold - f64::abs(sample);
            self.gain /= self.speed * self.speed;
        }
        self.gain = f64::max(f64::min(self.gain, 1.0), threshold);
        sample *= self.gain * self.gain;
        self.speed = f64::max(
            f64::min(
                (self.speed * (self.speed - 1.0) + f64::abs(sample * target)) / self.speed,
                target * 2.0,
            ),
            target,
        );
        sample
    }
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.noise = Default::default();
        self.speaker = Default::default();
        self.compressor = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let gains = guitar::voicing(params);
        let high = f64::from(params[6]).powf(scale);
        let low = f64::from(params[7]).powf(scale + 3.0);
        let trim = f64::from(params[9]);
        let amount = f64::from(params[0]);
        let poles = (amount.powf(3.0) * 20.0) as usize;
        let threshold = 1.0 - (amount * 0.9).powf(2.0);
        let speed = (f64::from(params[8]) * 180.0 + 20.0) * scale;
        let frequency = 0.9 / scale;
        let tuning = 0.618033988749894;
        self.eq.prepare(poles, left.len(), |_| {});
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.high_gain_input(*l, *r);
            for stage in 0..poles {
                frame = self.eq.equalize(stage, frame, &gains, frequency, tuning);
                for (ch, x) in frame.iter_mut().enumerate() {
                    *x = self.compressor[ch].process(*x, threshold, speed);
                }
            }
            let output = std::array::from_fn(|ch| {
                let sample = frame[ch]
                    .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2)
                    .sin();
                self.speaker[ch].process(sample, low, high) * trim
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
