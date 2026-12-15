//! DeNoise · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, pear};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeNoise",
    "rsdnoi",
    &[
        Parameter::new("High", 0.0),
        Parameter::new("HMid", 0.0),
        Parameter::new("Mid", 0.0),
        Parameter::new("LMid", 0.0),
        Parameter::new("Bass", 0.0),
        Parameter::new("Sub", 0.0),
        Parameter::new("Speed", 0.25),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

struct Channel {
    poles: [[pear::Pole; 5]; 9],
    levels: [f64; 6],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            poles: Default::default(),
            levels: [1.0; 6],
        }
    }
}
struct Settings {
    thresholds: [f64; 6],
    frequencies: [f64; 5],
    speed: f64,
    wet: f64,
}
impl Channel {
    fn reduce(&mut self, dry: f64, s: &Settings) -> f64 {
        let mut x = dry;
        // The nine crossover passes share six gain envelopes per channel.
        for poles in &mut self.poles {
            let mut low = x;
            let mut bands = [0.0; 6];
            for (i, (pole, freq)) in poles.iter_mut().zip(s.frequencies).enumerate() {
                let previous = low;
                low = pole.process(low, freq);
                bands[i] = previous - low;
            }
            bands[5] = low;
            x = 0.0;
            for (i, sample) in bands.into_iter().enumerate() {
                let frequency = if i == 0 { 1.0 } else { s.frequencies[i - 1] };
                let level = &mut self.levels[i];
                *level *= 1.0 - s.speed * frequency;
                if sample.abs() >= s.thresholds[i] {
                    *level += s.speed * 2.0 * frequency;
                }
                x += sample * level.min(1.0);
            }
        }
        let reference = if s.wet == 0.0 { x - dry } else { dry };
        x * s.wet + reference * (1.0 - s.wet)
    }
}
#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}
impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings {
            thresholds: std::array::from_fn(|i| (f64::from(params[i]) * 0.25).powf(4.0)),
            frequencies: pear::frequencies(sample_rate, [0.85, 1.9, 4.1, 6.2, 7.7]),
            speed: f64::from(params[6]).powf(3.0) / math::scale(sample_rate),
            wet: f64::from(params[7]),
        };
        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            let frame = [
                self.channels[0].reduce(x, &settings),
                self.channels[1].reduce(y, &settings),
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
