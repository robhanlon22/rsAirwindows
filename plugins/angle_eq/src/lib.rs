//! AngleEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "AngleEQ",
    "rsange",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.4),
        Parameter::new("Low", 0.5),
        Parameter::new("HiFreq", 0.8),
        Parameter::new("MHiFreq", 0.8),
        Parameter::new("MLoFreq", 0.2),
        Parameter::new("LoFreq", 0.2),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    high: Bank,
    mid_low: Bank,
    mid_high: Bank,
    low: Bank,
}
#[derive(Default)]
struct Pole {
    position: f64,
    angle: f64,
}

struct Bank([Pole; 35]);
impl Default for Bank {
    fn default() -> Self {
        Self(std::array::from_fn(|_| Pole::default()))
    }
}

impl Bank {
    fn split(&mut self, mut sample: f64, freq: f64) -> (f64, f64) {
        let depth = 3.0 + freq * 32.0;
        let mut high = sample;
        for pole in &mut self.0[..depth.ceil() as usize] {
            pole.angle = pole.angle * (1.0 - freq) + (sample - pole.position) * freq;
            let prediction = (pole.position + pole.angle * freq) * (1.0 - freq);
            sample = prediction + sample * freq;
            pole.position = prediction + sample * freq;
            high -= sample * (1.0 / depth);
        }
        (high, sample)
    }
}

impl Channel {
    fn equalize(&mut self, input: f64, [hi, upper, lower, lo]: [f64; 4], gains: [f64; 3]) -> f64 {
        let (high, _) = self.high.split(input, hi);
        let (mid, low) = self.mid_low.split(input, lower);
        let (_, mid) = self.mid_high.split(mid, upper);
        let (_, low) = self.low.split(low, lo);
        high * gains[0] + mid * gains[1] + low * gains[2]
    }
}
impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, mid, low, hi, upper, lower, lo, mix] = params.map(f64::from);
        let scale = math::scale(rate);
        let cutoffs = [
            hi.powf(scale),
            upper.powf(scale),
            lower.powf(scale + 3.0),
            lo.powf(scale + 3.0),
        ];
        let gains = [high, mid, low].map(|x| (x * 2.0).powf(2.0));
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                input[i] * dry + self.channels[i].equalize(input[i], cutoffs, gains) * wet
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
