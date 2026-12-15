//! MatrixVerb and Reverb. Four allpasses excite two banks of modulated
//! delay lines. The first taps of the banks can feed into one another.
use super::{Delay, four::diffuse};
use crate::{Precision, biquad, noise};
use std::array;

const BASE: [usize; 13] = [79, 73, 71, 67, 61, 59, 53, 47, 43, 41, 37, 31, 29];
const RATES: [f64; 8] = [
    0.003251, 0.002999, 0.002917, 0.002749, 0.002503, 0.002423, 0.002146, 0.002088,
];

#[derive(Debug)]
pub struct Settings {
    pub cutoff: f64,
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

#[derive(Debug)]
struct Channel {
    delays: [Delay; 13],
    phase: [f64; 8],
    feedback: [f64; 8],
}

impl Channel {
    fn new() -> Self {
        Self {
            delays: BASE.map(|n| Delay::new(n * 100)),
            phase: [0.0; 8],
            feedback: [0.0; 8],
        }
    }

    fn diffuse_input(&mut self, input: f64, tuning: &Tuning) -> [f64; 4] {
        array::from_fn(|i| {
            let line = &mut self.delays[8 + i];
            let len = tuning.lengths[8 + i];
            let next = if line.write >= len { 0 } else { line.write + 1 };
            let send = input - line.samples[next] * 0.5;
            send * 0.5 + line.push(send, len)
        })
    }

    fn modulate(&mut self, input: [f64; 8], s: &Settings, tuning: &Tuning) -> [f64; 8] {
        array::from_fn(|i| {
            let line = &mut self.delays[i];
            let length = tuning.lengths[i];
            line.push(input[i] + self.feedback[i], length);
            self.phase[i] += RATES[i] * s.speed;
            let offset = (self.phase[i].sin() + 1.0) * s.vibrato;
            let index = (line.write as f64 + offset) as usize;
            let frac = offset - offset.floor();
            let wrap = |index| {
                if index > length {
                    index - (length + 1)
                } else {
                    index
                }
            };
            let first = line.samples[wrap(index)];
            let second = line.samples[wrap(index + 1)];
            let interpolated = first * (1.0 - frac) + second * frac;
            (1.0 - tuning.blend) * interpolated + first * tuning.blend
        })
    }

    fn process(&mut self, x: f64, s: &Settings, tuning: &Tuning) -> f64 {
        let [i, j, k, l] = self.diffuse_input((x * s.wet).sin(), tuning);
        let [mut a, b, c, d, mut e, f, g, h] = self.modulate([l, k, j, i, i, j, k, l], s, tuning);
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
    filters: [biquad::Stereo; 3],
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Default for Tank {
    fn default() -> Self {
        let mut tank = Self {
            filters: Default::default(),
            channels: array::from_fn(|_| Channel::new()),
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
        for ch in &mut self.channels {
            ch.feedback.fill(0.0);
            ch.delays.iter_mut().for_each(Delay::reset);
        }
    }

    pub fn render(
        &mut self,
        precision: Precision,
        s: Settings,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tuning = s.tune();
        for (filter, resonance) in
            self.filters
                .iter_mut()
                .zip([1.618033988749895, 0.6180339887498949, 0.5])
        {
            filter.freq = s.cutoff;
            filter.reso = resonance;
            filter.tune_lowpass();
        }
        let [input, body, output] = &mut self.filters;
        let [a, b] = &mut self.channels;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let first = input.left(a.delays[12].push(dry[0], tuning.lengths[12]));
            let second = input.right(b.delays[12].push(dry[1], tuning.lengths[12]));
            let first = body.left(a.process(first, &s, &tuning));
            let second = body.right(b.process(second, &s, &tuning));
            let mut frame = [
                output.left(first.clamp(-1.0, 1.0).asin()),
                output.right(second.clamp(-1.0, 1.0).asin()),
            ];
            if s.wet != 1.0 {
                frame[0] += dry[0] * (1.0 - s.wet);
                frame[1] += dry[1] * (1.0 - s.wet);
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
