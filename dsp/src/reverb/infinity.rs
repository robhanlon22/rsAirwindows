//! Infinity's four parallel allpasses feed two independent four-line
//! feedback networks. Both generations use the same tap order within a
//! group and the same three low-pass filters around the delay network.

use super::{StereoDelay, delay::Forward, four, tone::Filters};
use crate::{math::infinity_feedback_gain, ramp::Crossfade, resample::WetClock};
use std::array;

type Frame = [f64; 2];
// Two feedback banks followed by the input allpasses.
const LINES: [[usize; 4]; 3] = [[79, 73, 71, 67], [61, 59, 53, 47], [43, 41, 37, 31]];

#[derive(Debug, Default, Clone, Copy)]
struct Slot {
    sample: Frame,
    remaining: f64,
}
#[derive(Debug)]
struct Return {
    line: Forward<Slot>,
    head: Crossfade<usize>,
    valid: usize,
}
impl Return {
    fn new(length: usize) -> Self {
        Self {
            line: Forward::new(length),
            head: Default::default(),
            valid: 0,
        }
    }
    fn reset(&mut self) {
        self.line.rewind();
        self.head = Default::default();
        self.valid = 0;
    }
    // At unity feedback a second read of the same stored energy can
    // excite a growing tone. Each frame can contribute at most once,
    // including fractional damping and overlap between the two heads.
    #[inline]
    fn take(&mut self, age: usize, requested: f64) -> Frame {
        if age > self.valid {
            return [0.; 2];
        }
        let slot = self.line.slot(age);
        let w = requested.min(slot.remaining);
        slot.remaining -= w;
        slot.sample.map(|x| x * w)
    }
    #[inline]
    fn read(&mut self, length: usize, damping: f64, ratio: f64) -> Frame {
        let primary = self.take(length, (1. - damping) * ratio);
        if damping == 0. {
            return primary;
        }
        let preview = self.take(length - 1, damping * ratio);
        array::from_fn(|ch| primary[ch] + preview[ch])
    }
    fn push(&mut self, write: Frame, length: usize, damping: f64, rate: f64) -> Frame {
        let (a, b, mix) = self.head.advance(length, rate);
        let mut output = self.read(a, damping, 1. - mix);
        if a != b {
            let other = self.read(b, damping, mix);
            for ch in 0..2 {
                output[ch] += other[ch];
            }
        }
        self.line.record(Slot {
            sample: write,
            remaining: 1.,
        });
        self.valid = (self.valid + 1).min(self.line.samples.len());
        output
    }
}
#[derive(Debug)]
struct Tank {
    rate: f64,
    delays: [Return; 8],
    diffusers: [StereoDelay; 4],
    heads: [Crossfade<usize>; 4],
    lengths: [[usize; 4]; 3],
    feedback: [Frame; 8],
    damping: [f64; 8],
}

impl Default for Tank {
    fn default() -> Self {
        Self {
            rate: WetClock::BASE,
            delays: array::from_fn(|i| Return::new(LINES[i / 4][i % 4] * 100)),
            diffusers: LINES[2].map(|n| StereoDelay::new(n * 100)),
            heads: Default::default(),
            lengths: [[0; 4]; 3],
            feedback: [[0.; 2]; 8],
            damping: [0.; 8],
        }
    }
}
impl Tank {
    fn prepare(&mut self, size: f64, damping: [f64; 8]) {
        self.lengths = LINES.map(|row| row.map(|n| (n as f64 * size) as usize));
        self.damping = damping;
    }
    fn allpasses(&mut self, input: Frame) -> [Frame; 4] {
        array::from_fn(|i| {
            let line = &mut self.diffusers[i];
            let delayed = self.heads[i].render(self.lengths[2][i], self.rate, |d| line.at_age(d));
            let send = array::from_fn(|ch| input[ch] - delayed[ch] * 0.5);
            line.record(send);
            array::from_fn(|ch| send[ch] * 0.5 + delayed[ch])
        })
    }
    #[inline]
    fn process(&mut self, sends: [Frame; 8], dry: Frame, feedback: f64) -> Frame {
        let taps: [Frame; 8] = array::from_fn(|i| {
            let write = array::from_fn(|ch| sends[i][ch] + self.feedback[i][ch] * feedback);
            self.delays[i].push(
                write,
                self.lengths[i / 4][i % 4],
                self.damping[i],
                self.rate,
            )
        });
        array::from_fn(|ch| {
            let dry_gain = infinity_feedback_gain(dry[ch]);
            for start in [0, 4] {
                let group = array::from_fn(|i| taps[start + i][ch]);
                let reflected = four::diffuse(group);
                // Each group's first line limits its own return. The other
                // three follow the dry input on the corresponding channel.
                self.feedback[start][ch] = reflected[0] * infinity_feedback_gain(group[0]);
                for (i, sample) in reflected.iter().enumerate().skip(1) {
                    self.feedback[start + i][ch] = sample * dry_gain;
                }
            }
            let [a, b, c, d, e, f, g, h] = taps.map(|tap| tap[ch]);
            (a + b + c + d + e + f + g + h) / 8.0
        })
    }
}

#[derive(Debug, Default)]
pub struct Network {
    filters: Filters,
    tank: Tank,
}

impl Network {
    pub fn reset(&mut self) {
        self.tank.delays.iter_mut().for_each(Return::reset);
        self.tank.diffusers.iter_mut().for_each(StereoDelay::reset);
        self.tank.heads = Default::default();
        self.tank.feedback = [[0.; 2]; 8];
        self.tank.damping = [0.; 8];
        self.filters = Filters::default();
    }

    pub fn tune(&mut self, rate: f64, filter: f64, size: f64, damping: [f64; 8], frames: usize) {
        if frames == 0 {
            return;
        }
        let cutoff = (filter.powf(2.0) * 9900.0 + 100.0) / rate;
        self.filters.tune(
            super::tone::Cutoff::Swept(cutoff),
            0.6180339887498949,
            filter * 0.5 + 0.11803398874989485,
        );
        self.tank.rate = rate;
        self.tank.prepare(size, damping);
    }

    #[inline]
    pub fn filter(&mut self, dry: Frame) -> Frame {
        self.filters.input(dry)
    }

    #[inline]
    pub fn diffuse(&mut self, input: Frame) -> [Frame; 4] {
        self.tank.allpasses(input)
    }

    #[inline]
    pub fn output(&mut self, sends: [Frame; 8], dry: Frame, feedback: f64) -> Frame {
        let tail = self.tank.process(sends, dry, feedback);
        self.filters.decode(tail)
    }
}

#[cfg(test)]
mod tests {
    use super::{Network, Tank};

    #[test]
    fn an_empty_block_cannot_retune_the_input_filter() {
        let mut network = Network::default();
        let mut render = |visit: bool| {
            network.reset();
            network.tune(44100., 1., 10., [0.; 8], 1);
            network.filter([1., -1.]);
            if visit {
                network.tune(44100., 0., 42., [0.5; 8], 0);
            }
            network.tune(44100., 1., 10., [0.; 8], 1);
            network.filter([0.; 2])
        };
        let expected = render(false);
        assert!(expected[0] > 0.5);
        assert_eq!(render(true), expected);
    }

    #[test]
    fn damping_spends_each_tap_once_even_when_it_falls() {
        for amounts in [[0.25; 5], [0., 0., 0.5, 0., 0.]] {
            let mut tank = Tank::default();
            let mut pulse = [[0.; 2]; 8];
            pulse[0] = [1., -1.];
            let early = amounts[2];
            for (amount, expected) in amounts.into_iter().zip([0., 0., early, 1. - early, 0.]) {
                // A three-frame first line makes the preview easy to see.
                tank.prepare(3.5 / 79., [amount; 8]);
                let output = tank.process(pulse, [0.; 2], 0.);
                assert_eq!(output, [expected / 8., -expected / 8.]);
                pulse[0] = [0.; 2];
            }
        }
    }

    #[test]

    fn reopening_uses_only_the_fraction_left_after_a_shorter_read() {
        let mut line = super::Return::new(4700);
        let impulse = [1., -1.];
        assert_eq!(line.push(impulse, 4700, 0., 44_100.), [0.; 2]);
        let mut sum = 0.;
        let early = 47. * 500. / 44100.;
        for tick in 1..=4700 {
            let delay = if tick <= 47 { 47 } else { 4700 };
            let damping = if tick == 4699 { 0.5 } else { 0. };
            let [l, r] = line.push([0.; 2], delay, damping, 44_100.);
            let expected = match tick {
                47 => early,
                4699 => 1. - early,
                _ => 0.,
            };
            assert!(
                (l - expected).abs() < 1e-14 && l == -r,
                "tick {tick} gave {l}"
            );
            sum += l;
        }
        assert_eq!(sum, 1.);
    }

    #[test]
    fn resizing_and_damping_cannot_spend_more_than_the_recorded_energy() {
        let mut line = super::Return::new(257);
        let mut input = 0.;
        let mut output = 0.;
        let mut seed = 35_u32;
        for i in 0..200_000 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let v = f64::from(seed) / f64::from(u32::MAX);
            let x = if i < 199_700 { v - 0.5 } else { 0. };
            input += x * x;
            let [l, r] = line.push([x, -x], 47 + i % 211, v * 0.5, 44_100.);
            output += l * l;
            assert_eq!(l, -r);
            assert!(output <= input);
        }
        assert!(output > input * 0.05);
    }
}
