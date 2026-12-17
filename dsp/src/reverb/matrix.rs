//! Reverb stages that return the first mixed tap. Early reflections stay on
//! their input channel. The late tail feeds the opposite channel each sample.

use super::{
    Banks, Delay, RoomPositions, delay_banks, diffuse_six, diffuse_three, reset_banks,
    stereo_layout,
};
use std::array;

/// A quiet retune keeps the write position. Mute a lap of reads instead
/// of clearing both buffers during the audio callback.
#[derive(Debug)]
struct QuietTap {
    line: Delay,
    length: usize,
    remaining: usize,
}

impl QuietTap {
    fn new(maximum: usize) -> Self {
        Self {
            line: Delay::new(maximum),
            length: maximum,
            remaining: 0,
        }
    }

    fn reset(&mut self) {
        self.line.reset();
        self.length = self.line.samples.len() - 1;
        self.remaining = 0;
    }

    fn retune(&mut self, length: usize) {
        self.length = length;
        // Include the current slot. A write outside the new ring wraps
        // without refreshing any part of the new delay.
        self.remaining = length + 1 + usize::from(self.line.write > length);
    }

    fn current(&self) -> f64 {
        if self.remaining == 0 {
            self.line.current()
        } else {
            0.0
        }
    }

    #[inline]
    fn push(&mut self, sample: f64) -> f64 {
        let value = self.line.push(sample, self.length);
        if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining > 0 {
                return 0.0;
            }
        }
        value
    }
}

#[derive(Debug)]
pub struct EarlyMatrix {
    delays: [[[QuietTap; 3]; 3]; 2],
    positions: RoomPositions,
    next: usize,
}

impl EarlyMatrix {
    pub fn new(lengths: [[usize; 6]; 6]) -> Self {
        let positions = RoomPositions::new(lengths);
        let longest = positions.at(1.0);
        Self {
            delays: stereo_layout(longest).map(|bank| bank.map(|row| row.map(QuietTap::new))),
            positions,
            next: 0,
        }
    }

    pub fn reset(&mut self) {
        for tap in self.delays.iter_mut().flatten().flatten() {
            tap.reset();
        }
        self.next = 0;
    }

    pub fn lengths_for(&self, position: f32) -> [[usize; 3]; 3] {
        self.positions.at(position)
    }

    /// Check one tap per tick and retune only quiet pairs.
    /// Left rows correspond to right columns in reverse stage order.
    pub fn retune_if_quiet(&mut self, target: &[[usize; 3]; 3], input: [f64; 2]) {
        let row = self.next / 3;
        let column = self.next % 3;
        self.next = (self.next + 1) % 9;
        let length = target[row][column];
        if length == self.delays[0][row][column].length {
            return;
        }
        let [left, right] = &mut self.delays;
        let left = &mut left[row][column];
        let right = &mut right[2 - column][row];
        let level = input[0].abs() + input[1].abs() + left.current().abs() + right.current().abs();
        if level < 0.06125 {
            left.retune(length);
            right.retune(length);
        }
    }

    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let mut output = [0.0; 2];
        for (ch, stages) in self.delays.iter_mut().enumerate() {
            let mut values = [input[ch]; 3];
            for taps in stages {
                for (value, tap) in values.iter_mut().zip(taps) {
                    *value = tap.push(*value);
                }
                values = diffuse_three(values);
            }
            output[ch] = values[0] * -0.0625;
        }
        output
    }
}

#[derive(Debug)]
pub struct LateMatrix {
    delays: Banks<6>,
    feedback: [[f64; 6]; 2],
    previous_first: [f64; 2],
    high_pass: [[f64; 3]; 2],
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Topology {
    Householder,
    AveragedHouseholder { noise: f64 },
    Conference,
    FilteredConference { noise: f64 },
}

impl Topology {
    #[inline]
    fn diffuse(self, taps: [f64; 6]) -> [f64; 6] {
        match self {
            Self::Householder | Self::AveragedHouseholder { .. } => diffuse_six(taps),
            Self::Conference | Self::FilteredConference { .. } => {
                // The diagonal is zero. Keep each row's original reduction
                // order, since rounding differences recirculate in the tail.
                let [a, b, c, d, e, f] = taps;
                [
                    b + c + d + e + f,
                    a + c + f - (d + e),
                    a + b + d - (e + f),
                    a + c + e - (b + f),
                    a + d + f - (b + c),
                    a + b + e - (c + d),
                ]
            }
        }
    }
}

impl LateMatrix {
    /// Only the initial construction allocates delay storage. A host reset
    /// reuses all 72 buffers and clears both feedback paths.
    pub fn new(lengths: [[usize; 6]; 6]) -> Self {
        Self {
            delays: delay_banks(lengths),
            feedback: [[0.0; 6]; 2],
            previous_first: [0.0; 2],
            high_pass: [[0.0; 3]; 2],
        }
    }

    pub fn reset(&mut self) {
        reset_banks(&mut self.delays);
        self.feedback = [[0.0; 6]; 2];
        self.previous_first = [0.0; 2];
        self.high_pass = [[0.0; 3]; 2];
    }

    pub fn process(
        &mut self,
        input: [f64; 2],
        regen: f64,
        gain: f64,
        topology: Topology,
    ) -> [f64; 2] {
        let previous = self.feedback;
        let mut output = [0.0; 2];
        for (ch, stages) in self.delays.iter_mut().enumerate() {
            // Rotate the feedback by one tap before injecting the input.
            let mut incoming = previous[ch];
            if let Topology::AveragedHouseholder { noise }
            | Topology::FilteredConference { noise } = topology
            {
                incoming[1] += noise;
            }
            let mut values = array::from_fn(|i| {
                let reflection = incoming[(i + 1) % 6] * regen;
                input[ch] + reflection
            });
            for stage in stages {
                for (value, delay) in values.iter_mut().zip(stage) {
                    *value = delay.process(*value);
                }
                values = topology.diffuse(values);
            }

            // Listen before applying the filters to the returning path.
            output[ch] = values[0] * gain;
            let other = 1 - ch;
            match topology {
                Topology::AveragedHouseholder { .. } => {
                    let first = values[0];
                    values[0] = (first + self.previous_first[other]) * 0.5;
                    self.previous_first[other] = first;
                }
                Topology::FilteredConference { .. } => {
                    // kRockstar2 smooths the first two taps, leaves the third
                    // alone and removes low frequencies from the last three.
                    for (value, memory) in values[3..].iter_mut().zip(&mut self.high_pass[other]) {
                        *memory *= 0.25;
                        *value -= *memory * 0.125;
                        *memory += *value;
                    }
                    for (value, old) in values[..2].iter_mut().zip(previous[other]) {
                        *value = (*value + old) * 0.5;
                    }
                }
                Topology::Householder | Topology::Conference => {}
            }
            self.feedback[other] = values;
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retuning_mid_lap_matches_a_cleared_line() {
        let mut seed = 1_u32;
        for maximum in 0..=29 {
            let mut tap = QuietTap::new(maximum);
            let mut cleared = Delay::new(maximum);
            let mut length = maximum;
            for step in 0..4096 {
                seed = seed.wrapping_mul(16_807);
                if step % 257 == 0 {
                    tap.reset();
                    cleared.reset();
                    length = maximum;
                } else if seed.is_multiple_of(7) {
                    length = (seed as usize / 7) % (maximum + 1);
                    tap.retune(length);
                    cleared.clear_history();
                }
                assert_eq!(tap.current(), cleared.current());
                let sample = f64::from(step);
                assert_eq!(tap.push(sample), cleared.push(sample, length));
            }
        }
    }

    #[test]
    fn early_position_waits_for_quiet_and_updates_matching_stereo_taps() {
        let lengths = array::from_fn(|r| array::from_fn(|c| r * 6 + c));
        let mut matrix = EarlyMatrix::new(lengths);
        let target = matrix.lengths_for(0.0);
        let active = |m: &EarlyMatrix| {
            m.delays.each_ref().map(|bank| {
                bank.each_ref()
                    .map(|row| row.each_ref().map(|tap| tap.length))
            })
        };
        let initial = active(&matrix);
        matrix.retune_if_quiet(&target, [0.0625, 0.0]);
        assert_eq!(active(&matrix), initial);
        for _ in 1..9 {
            matrix.retune_if_quiet(&target, [0.0; 2]);
        }
        assert_eq!(active(&matrix)[0][0][0], initial[0][0][0]);
        assert_eq!(active(&matrix)[1][2][0], initial[1][2][0]);
        matrix.retune_if_quiet(&target, [0.0; 2]);
        assert_eq!(active(&matrix), stereo_layout(target));
    }

    #[test]
    fn right_za_and_zb_have_independent_delays() {
        // The right channel reads columns in reverse. Isolate the fifth
        // tap of the last three stages (ZB, ZA, Y). Delaying Y prevents
        // the final two Householder reflections from cancelling out ZA.
        let mut lengths = [[0; 6]; 6];
        lengths[4][2] = 3;
        lengths[4][1] = 2;
        lengths[4][0] = 1;
        let mut matrix = LateMatrix::new(lengths);
        let impulse = [216.0, 270.0, 270.0, -162.0, 135.0, -108.0, 108.0, 0.0];
        for (i, expected) in impulse.into_iter().enumerate() {
            let input = [0.0, if i == 0 { 1.0 } else { 0.0 }];
            let output = matrix.process(input, 0.0, 1.0, Topology::Householder);
            assert_eq!(output, [0.0, expected]);
        }
    }

    #[test]
    fn reset_clears_filtered_feedback_and_pending_echoes() {
        let lengths = [[1; 6]; 6];
        for topology in [
            Topology::AveragedHouseholder { noise: 0.0 },
            Topology::FilteredConference { noise: 0.0 },
        ] {
            let mut matrix = LateMatrix::new(lengths);
            for _ in 0..12 {
                matrix.process([1.0, -0.25], 0.001, 1.0, topology);
            }
            matrix.reset();
            for _ in 0..24 {
                assert_eq!(matrix.process([0.0; 2], 0.001, 1.0, topology), [0.0; 2]);
            }
        }
    }
}
