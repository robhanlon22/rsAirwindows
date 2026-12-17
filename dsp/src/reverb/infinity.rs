//! Infinity's four parallel allpasses feed two independent four-line
//! feedback networks. Both generations use the same tap order within a
//! group and the same three low-pass filters around the delay network.

use super::{RoomHistory, StereoDelay, four, tone::Filters};
use crate::math::infinity_feedback_gain;
use std::array;

type Frame = [f64; 2];
// Two feedback banks followed by the input allpasses.
const LINES: [[usize; 4]; 3] = [[79, 73, 71, 67], [61, 59, 53, 47], [43, 41, 37, 31]];

#[derive(Debug)]
struct Tank {
    delays: [[StereoDelay; 4]; 3],
    history: RoomHistory<3, 4>,
    feedback: [Frame; 8],
    damping: [f64; 8],
}

impl Default for Tank {
    fn default() -> Self {
        Self {
            delays: LINES.map(|row| row.map(|n| StereoDelay::new(n * 100))),
            history: RoomHistory::default(),
            feedback: [[0.; 2]; 8],
            damping: [0.; 8],
        }
    }
}

impl Tank {
    fn prepare(&mut self, size: f64, damping: [f64; 8], frames: usize) -> bool {
        let old = self.history.lengths;
        let moving = self
            .history
            .prepare_ticks(size, frames, &self.delays, |size| {
                LINES.map(|row| row.map(|x| (x as f64 * size) as usize))
            });
        if old != self.history.lengths || self.damping != damping {
            for (i, &amount) in damping.iter().enumerate() {
                let (row, col) = (i / 4, i % 4);
                let line = &mut self.delays[row][col];
                let slot = line.next(old[row][col]);
                let before = self.damping[i];
                // Damping borrowed part of this tap on the last frame.
                // If Size strands it at a wrap, the slot could later be
                // used at full weight. Keep only its unread fraction.
                let next = line.next(self.history.lengths[row][col]);
                let after = if next == slot { amount } else { 0. };
                if before > after {
                    let keep = (1. - before) / (1. - after);
                    line.samples[slot] =
                        line.samples[slot].map(|x| crate::noise::flush_tiny(x * keep));
                }
            }
            self.damping = damping;
        }
        moving
    }

    #[inline]
    fn allpasses<const MOVING: bool>(&mut self, input: Frame) -> [Frame; 4] {
        array::from_fn(|i| {
            let line = &mut self.delays[2][i];
            let ahead = self.history.ahead::<MOVING>(2, i, line);
            let send = array::from_fn(|ch| input[ch] - ahead[ch] * 0.5);
            let delayed = self.history.push::<MOVING>(2, i, line, send);
            array::from_fn(|ch| send[ch] * 0.5 + delayed[ch])
        })
    }

    #[inline]
    fn process<const MOVING: bool>(
        &mut self,
        sends: [Frame; 8],
        dry: Frame,
        feedback: f64,
    ) -> Frame {
        let taps: [Frame; 8] = array::from_fn(|i| {
            let write = array::from_fn(|ch| sends[i][ch] + self.feedback[i][ch] * feedback);
            let (row, col) = (i / 4, i % 4);
            let line = &mut self.delays[row][col];
            let tap = self.history.push::<MOVING>(row, col, line, write);
            let fraction = self.damping[i];
            if fraction == 0. {
                return tap;
            }
            let ahead = self.history.ahead::<MOVING>(row, col, line);
            array::from_fn(|ch| tap[ch] * (1. - fraction) + ahead[ch] * fraction)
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
        for line in self.tank.delays.iter_mut().flatten() {
            line.reset();
        }
        self.tank.history = RoomHistory::default();
        self.tank.feedback = [[0.; 2]; 8];
        self.tank.damping = [0.; 8];
        self.filters = Filters::default();
    }

    /// Return whether this block needs tracked reads after a resize.
    /// Pass the result as the const parameter to both delay stages.
    #[must_use]
    pub fn tune(
        &mut self,
        rate: f64,
        filter: f64,
        size: f64,
        damping: [f64; 8],
        frames: usize,
    ) -> bool {
        if frames == 0 {
            return false;
        }
        let cutoff = (filter.powf(2.0) * 9900.0 + 100.0) / rate;
        self.filters.tune(
            super::tone::Cutoff::Swept(cutoff),
            0.6180339887498949,
            filter * 0.5 + 0.11803398874989485,
        );
        self.tank.prepare(size, damping, frames)
    }

    #[inline]
    pub fn filter(&mut self, dry: Frame) -> Frame {
        self.filters.input(dry)
    }

    #[inline]
    pub fn diffuse<const MOVING: bool>(&mut self, input: Frame) -> [Frame; 4] {
        self.tank.allpasses::<MOVING>(input)
    }

    #[inline]
    pub fn output<const MOVING: bool>(
        &mut self,
        sends: [Frame; 8],
        dry: Frame,
        feedback: f64,
    ) -> Frame {
        let tail = self.tank.process::<MOVING>(sends, dry, feedback);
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
            assert!(!network.tune(44100., 1., 10., [0.; 8], 1));
            network.filter([1., -1.]);
            if visit {
                assert!(!network.tune(44100., 0., 42., [0.5; 8], 0));
            }
            assert!(!network.tune(44100., 1., 10., [0.; 8], 1));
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
                assert!(!tank.prepare(3.5 / 79., [amount; 8], 1));
                let output = tank.process::<false>(pulse, [0.; 2], 0.);
                assert_eq!(output, [expected / 8., -expected / 8.]);
                pulse[0] = [0.; 2];
            }
        }
    }

    #[test]
    fn a_preview_skipped_at_wrap_can_only_return_its_unused_fraction() {
        let mut tail = Tank::default();
        assert!(!tail.prepare(100., [0.; 8], 48));
        let mut pulse = [[0.; 2]; 8];
        pulse[7] = [1., -1.];
        let quiet = [[0.; 2]; 8];
        for _ in 0..47 {
            tail.process::<false>(quiet, [0.; 2], 0.);
        }
        tail.process::<false>(pulse, [0.; 2], 0.);
        for volume in [0.5, 0.25, 0.125] {
            assert!(tail.prepare(1., [0.; 8], 47));
            for _ in 0..47 {
                tail.process::<true>(quiet, [0.; 2], 0.);
            }
            assert!(tail.prepare(1.022275, [0.5; 8], 1));
            let echo = tail.process::<true>(quiet, [0.; 2], 0.);
            assert_eq!(echo, [volume / 8., -volume / 8.]);
        }
    }
}
