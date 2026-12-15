//! Logical4 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, math, noise, sag};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Logical4",
    "rslogv",
    &[
        Parameter::new("Threshold", 0.5)
            .linear(-20.0, 20.0)
            .unit("dB"),
        Parameter::new("Ratio", 0.2)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("/1"),
        Parameter::new("Speed", 0.192_020_21)
            .curve(|x| x * x * 99.0 + 1.0)
            .unit("ms"),
        Parameter::new("MakeupGn", 0.5)
            .linear(-20.0, 20.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const SPAN: usize = 499;

struct Response {
    retention: f64,
    rate: f64,
}

struct Detector {
    target: f64,
    previous: f64,
}
impl Default for Detector {
    fn default() -> Self {
        Self {
            target: 1.0,
            previous: 0.0,
        }
    }
}
impl Detector {
    fn follow(&mut self, x: f64, rate: f64) -> (f64, f64) {
        const GOLDEN: f64 = 0.6180339887498949;
        let input = (x * GOLDEN + self.previous * (1.0 - GOLDEN) + 1.0).max(0.001);
        self.previous = x;
        let square = input * input;
        let weight = (rate * (square + 1.0)).min(1.0);
        self.target = self.target * (1.0 - weight) + square * weight;
        ((1.0 / self.target).powf(2.0), (input / 2.0).min(1.0))
    }
}

struct Channel {
    history: Box<[f64]>,
    sag: f64,
    positive: Detector,
    negative: Detector,
    gains: [[f64; 2]; 2],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            history: buffer(None, 0.0, 2 * SPAN + 1),
            sag: 0.0,
            positive: Default::default(),
            negative: Default::default(),
            gains: [[1.0; 2]; 2],
        }
    }
}
impl Channel {
    fn reset(&mut self) {
        self.history.fill(0.0);
        self.sag = 0.0;
        self.positive = Default::default();
        self.negative = Default::default();
        self.gains = [[1.0; 2]; 2];
    }
    fn sag(&mut self, x: f64, cursor: usize, delay: usize) -> f64 {
        let [[ap, an], [bp, bn]] = self.gains;
        let intensity = 0.0445556 - (ap + bp + an + bn) * 0.0033002236853241027;
        sag::apply::<SPAN>(
            x,
            &mut self.history,
            &mut self.sag,
            cursor,
            delay,
            intensity,
        )
    }
    fn compress(&mut self, x: f64, other: &mut Channel, lane: usize, response: &Response) -> f64 {
        let (positive, pos_mix) = self.positive.follow(x, response.rate);
        let (negative, neg_mix) = self.negative.follow(-x, response.rate);
        let polarity = usize::from(x <= 0.0);
        let gain = &mut self.gains[lane][polarity];
        let linked = &mut other.gains[lane][polarity];
        *gain = *gain * response.retention + [positive, negative][polarity] * response.rate;
        if *linked > *gain {
            *linked = (*linked + *gain) * 0.5;
        }
        let [pos, neg] = self.gains[lane];
        (x * (pos * pos_mix + neg * neg_mix)).clamp(-36.0, 36.0)
    }
}

#[derive(Default)]
struct State {
    stages: [[Channel; 2]; 3],
    lane: usize,
    cursor: usize,
    noise: noise::Stereo,
}
impl Kernel<5> for State {
    fn reset(&mut self) {
        for channel in self.stages.iter_mut().flatten() {
            channel.reset();
        }
        self.lane = 0;
        self.cursor = 0;
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[threshold, ratio, speed, makeup, wet] = params;
        let scale = math::scale(rate);
        let drive = 10.0_f64.powf(-(f64::from(threshold) * 40.0 - 20.0) / 20.0);
        let output = 10.0_f64.powf((f64::from(makeup) * 40.0 - 20.0) / 20.0);
        let attack = 10.0 / (f64::from(speed * speed) * 99.0 + 1.0).sqrt();
        let a = 0.000782 * attack / scale;
        let b = 0.000819 * attack / scale;
        let c = 0.000857 / scale;
        // The third stage applies attack only to its new contribution.
        let responses = [
            Response {
                retention: 1.0 - a,
                rate: a,
            },
            Response {
                retention: 1.0 - b,
                rate: b,
            },
            Response {
                retention: 1.0 - c,
                rate: c * attack,
            },
        ];
        let delay = ((2.42 * scale) as usize).clamp(1, 498);
        let depth = ((f64::from(ratio * ratio) * 15.0 + 1.0).sqrt() - 1.0).clamp(0.0, 2.99999);
        let last = depth as usize;
        let blend = depth.fract();
        for (l, r) in left.iter_mut().zip(right) {
            self.cursor = self.cursor.checked_sub(1).unwrap_or(SPAN);
            let mut frame = self.noise.input(*l, *r);
            let dry = frame.map(|v| f64::from(v as f32));
            let mut previous = dry;
            let mut current = dry;
            for (i, [a, b]) in self.stages[..=last].iter_mut().enumerate() {
                let gain = if i == 0 { drive } else { 1.0 };
                let x = a.sag(frame[0], self.cursor, delay) * gain;
                let y = b.sag(frame[1], self.cursor, delay) * gain;
                // Both sag calculations precede the cross-linked gain updates.
                frame = [
                    a.compress(x, b, self.lane, &responses[i]),
                    b.compress(y, a, self.lane, &responses[i]),
                ];
                previous = current;
                current = frame.map(|v| v / drive);
            }
            self.lane ^= 1;
            let processed = std::array::from_fn(|i| {
                (previous[i] * (1.0 - blend) + current[i] * blend) * output
            });
            [*l, *r] = self
                .noise
                .output(math::mix(dry, processed, f64::from(wet)), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, State};
    #[test]
    fn third_stage_tracks_both_positive_detectors() {
        let mut state = State::default();
        state.render(
            airwindows_dsp::Precision::Double,
            44100.0,
            &[0.5, 1.0, 0.2, 0.5, 1.0],
            &mut [-0.25; 32],
            &mut [0.75; 32],
        );
        assert!(state.stages[2][1].positive.target > 1.0);
        assert!(state.stages[2][0].positive.target < 1.0);
    }
}
