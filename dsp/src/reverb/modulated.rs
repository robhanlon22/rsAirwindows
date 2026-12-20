//! MatrixVerb and Reverb. Four allpasses excite two banks of modulated
//! delay lines. The first taps of the banks can feed into one another.
pub use super::tone::Cutoff;
use super::{StereoDelay, delay::fractional_tap, four::diffuse, tone::Filters};
use crate::{
    Precision, noise,
    ramp::{Control, Crossfade},
    resample::WetClock,
};
use std::array;

type Frame = [f64; 2];

const BASE: [usize; 13] = [79, 73, 71, 67, 61, 59, 53, 47, 43, 41, 37, 31, 29];
const RATES: [f64; 8] = [
    0.003251, 0.002999, 0.002917, 0.002749, 0.002503, 0.002423, 0.002146, 0.002088,
];

#[derive(Debug)]
pub struct Settings {
    pub cutoff: Cutoff,
    pub size: f64,
    pub damping: f64,
    pub speed: f64,
    pub vibrato: f64,
    pub cross: f64,
    pub wet: f64,
}

#[derive(Debug)]
struct Tuning {
    lengths: [usize; 13],
    blend: f64,
    regen: f64,
}

impl Settings {
    fn tune(&self) -> Tuning {
        let size = self.size;
        let mut lengths = BASE.map(|length| (length as f64 * size) as usize);
        lengths[12] = (29.0 * size - 56.0 * size * self.cross.abs()) as usize;
        let depth = 1.0 - (1.0 - (0.82 - (self.damping + size * 0.002))).powf(4.0);
        Tuning {
            lengths,
            blend: 0.955 - size * 0.007,
            regen: depth * (0.5 - self.cross.abs() * 0.031),
        }
    }
}

#[derive(Debug, Default)]
struct Channel {
    phase: [f64; 8],
    feedback: [f64; 8],
}

impl Channel {
    fn mix(&mut self, taps: [f64; 8], s: &Settings, tuning: &Tuning) -> f64 {
        let [mut a, b, c, d, mut e, f, g, h] = taps;
        // The return path intentionally sees the updated first tap.
        a = a * (1.0 - s.cross.abs()) + e * s.cross;
        e = e * (1.0 - s.cross.abs()) + a * s.cross;
        self.feedback[..4].copy_from_slice(&diffuse([a, b, c, d]).map(|x| x * tuning.regen));
        self.feedback[4..].copy_from_slice(&diffuse([e, f, g, h]).map(|x| x * tuning.regen));
        (a + b + c + d + e + f + g + h) / 8.0
    }
}

#[derive(Debug)]
pub struct Tank {
    filters: Filters,
    clock: WetClock,
    mix: Control,
    channels: [Channel; 2],
    delays: [StereoDelay; 13],
    heads: [Crossfade<usize>; 13],
    noise: noise::Stereo,
}

impl Default for Tank {
    fn default() -> Self {
        const MAX_SIZE: usize = 100;
        let mut tank = Self {
            filters: Default::default(),
            clock: Default::default(),
            mix: Default::default(),
            channels: Default::default(),
            delays: BASE.map(|n| StereoDelay::new(n * MAX_SIZE)),
            heads: Default::default(),
            noise: Default::default(),
        };
        tank.seed_phases();
        tank
    }
}

impl Tank {
    fn seed_phases(&mut self) {
        let mut random = noise::Random::new();
        for ch in &mut self.channels {
            ch.phase = array::from_fn(|_| f64::from(random.next_int().wrapping_mul(-2147483647)));
        }
    }

    pub fn reset(&mut self) {
        self.seed_phases();
        self.noise = Default::default();
        self.filters = Default::default();
        self.clock = Default::default();
        self.mix = Default::default();
        for ch in &mut self.channels {
            ch.feedback.fill(0.0);
        }
        self.delays.iter_mut().for_each(StereoDelay::reset);
        self.heads = Default::default();
    }

    fn diffuse_input(&mut self, input: Frame, tuning: &Tuning) -> [Frame; 4] {
        array::from_fn(|i| {
            let line = &mut self.delays[8 + i];
            let len = tuning.lengths[8 + i];
            // Read the same pair of taps for the subtract and add.
            let delayed = self.heads[8 + i].render(len, WetClock::BASE, |d| line.at_age(d));
            let send: Frame = array::from_fn(|ch| input[ch] - delayed[ch] * 0.5);
            line.record(send);
            array::from_fn(|ch| send[ch] * 0.5 + delayed[ch])
        })
    }

    // Both channels write to the same position but read at independent phases.
    fn modulate(&mut self, input: [Frame; 8], s: &Settings, tuning: &Tuning) -> [[f64; 8]; 2] {
        let mut out = [[0.; 8]; 2];
        for (i, frame) in input.into_iter().enumerate() {
            let line = &mut self.delays[i];
            let length = tuning.lengths[i];
            let offsets: [_; 2] = array::from_fn(|ch| {
                let phase = &mut self.channels[ch].phase[i];
                *phase += RATES[i] * s.speed;
                fractional_tap(0, (phase.sin() + 1.) * s.vibrato)
            });
            let tap = self.heads[i].render(length, WetClock::BASE, |age| {
                array::from_fn(|ch| {
                    // The shortest of these eight lines is 470 samples.
                    // Its oscillator reaches at most 205.4 samples.
                    let (offset, frac) = offsets[ch];
                    let first = line.at_age(age - offset)[ch];
                    let second = line.at_age(age - offset - 1)[ch];
                    let interpolated = first * (1. - frac) + second * frac;
                    (1. - tuning.blend) * interpolated + first * tuning.blend
                })
            });
            line.record(array::from_fn(|ch| {
                frame[ch] + self.channels[ch].feedback[i]
            }));
            for ch in 0..2 {
                out[ch][i] = tap[ch];
            }
        }
        out
    }

    pub fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        s: &Settings,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tuning = s.tune();
        if self.clock.ticks(rate, left.len()) > 0 {
            self.filters
                .tune(s.cutoff, 1.618033988749895, 0.6180339887498949);
        }
        for (left, right) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left, *right);
            let wet = self.mix.at_rate(s.wet, rate);
            if let Some(input) = self.clock.input(dry, rate) {
                let delayed = self.heads[12].render(tuning.lengths[12], WetClock::BASE, |d| {
                    self.delays[12].at_age(d)
                });
                self.delays[12].record(input);
                let input = self
                    .filters
                    .input(delayed)
                    .map(|sample| (sample * wet).sin());
                let [i, j, k, l] = self.diffuse_input(input, &tuning);
                let taps = self.modulate([l, k, j, i, i, j, k, l], s, &tuning);
                let tail = array::from_fn(|ch| self.channels[ch].mix(taps[ch], s, &tuning));
                self.clock.push(self.filters.decode(tail));
            }
            // The wet gain acts on the send. Closing it does not cut the tail.
            let mut frame = self.clock.smooth();
            for ch in 0..2 {
                frame[ch] += dry[ch] * (1. - wet);
            }
            [*left, *right] = self.noise.output(frame, precision);
        }
    }
}
