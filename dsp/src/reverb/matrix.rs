//! Reverb stages that return the first mixed tap. Early reflections stay on
//! their input channel. The late tail feeds the opposite channel each sample.

use super::{delay_banks, diffuse_six, diffuse_three, reset_banks, stereo_layout, Banks, Early};
use std::array;

#[derive(Debug)]
pub(crate) struct EarlyMatrix {
    delays: Banks<3>,
    positions: [usize; 36],
    lengths: [[[usize; 3]; 3]; 2],
    next: usize,
}

impl EarlyMatrix {
    pub(crate) fn initialize(lengths: [[usize; 6]; 6], old: Option<&mut Self>) -> Self {
        let (positions, delays) = match old {
            Some(old) => {
                reset_banks(&mut old.delays);
                (old.positions, std::mem::take(&mut old.delays))
            }
            None => {
                let mut positions = array::from_fn(|i| lengths[i / 6][i % 6]);
                positions.sort_unstable();
                let longest = Early::at_position(&positions, 27);
                (positions, delay_banks(longest))
            }
        };
        Self {
            delays,
            positions,
            lengths: stereo_layout(Early::at_position(&positions, 27)),
            next: 0,
        }
    }

    pub(crate) fn lengths_for(&self, position: f32) -> [[usize; 3]; 3] {
        let start = (f64::from(position) * 27.0) as usize;
        Early::at_position(&self.positions, start)
    }

    /// kWoodRoom adjusts every tap at the start of each block.
    pub(crate) fn set_position(&mut self, position: f32) {
        self.lengths = stereo_layout(self.lengths_for(position));
    }

    /// Other rooms check one tap per tick and retune only quiet pairs.
    /// Left rows correspond to right columns in reverse stage order.
    pub(crate) fn retune_if_quiet(&mut self, target: &[[usize; 3]; 3], input: [f64; 2]) {
        let row = self.next / 3;
        let column = self.next % 3;
        self.next = (self.next + 1) % 9;
        let length = target[row][column];
        if length == self.lengths[0][row][column] {
            return;
        }
        let [left, right] = &mut self.delays;
        let left = &mut left[row][column];
        let right = &mut right[2 - column][row];
        let level = input[0].abs() + input[1].abs() + left.current().abs() + right.current().abs();
        if level < 0.06125 {
            left.clear_history();
            right.clear_history();
            self.lengths[0][row][column] = length;
            self.lengths[1][2 - column][row] = length;
        }
    }

    pub(crate) fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let mut output = [0.0; 2];
        for (ch, stages) in self.delays.iter_mut().enumerate() {
            let mut values = [input[ch]; 3];
            for (taps, lengths) in stages.iter_mut().zip(self.lengths[ch]) {
                for ((value, delay), length) in values.iter_mut().zip(taps).zip(lengths) {
                    *value = delay.push(*value, length);
                }
                values = diffuse_three(values);
            }
            output[ch] = values[0] * -0.0625;
        }
        output
    }
}

#[derive(Debug)]
pub(crate) struct LateMatrix {
    delays: Banks<6>,
    feedback: [[f64; 6]; 2],
    previous_first: [f64; 2],
    high_pass: [[f64; 3]; 2],
}

#[derive(Clone, Copy)]
pub(crate) enum Topology {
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
    pub(crate) fn initialize(lengths: [[usize; 6]; 6], old: Option<&mut Self>) -> Self {
        let delays = match old {
            Some(old) => {
                reset_banks(&mut old.delays);
                std::mem::take(&mut old.delays)
            }
            None => delay_banks(lengths),
        };
        Self {
            delays,
            feedback: [[0.0; 6]; 2],
            previous_first: [0.0; 2],
            high_pass: [[0.0; 3]; 2],
        }
    }

    pub(crate) fn process(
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
                match topology {
                    Topology::Householder | Topology::AveragedHouseholder { .. } => {
                        input[ch] + reflection
                    }
                    Topology::Conference | Topology::FilteredConference { .. } => {
                        reflection + input[ch]
                    }
                }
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
    fn early_position_waits_for_quiet_and_updates_matching_stereo_taps() {
        let lengths = array::from_fn(|r| array::from_fn(|c| r * 6 + c));
        let mut matrix = EarlyMatrix::initialize(lengths, None);
        let target = matrix.lengths_for(0.0);
        let initial = matrix.lengths;
        matrix.retune_if_quiet(&target, [0.0625, 0.0]);
        assert_eq!(matrix.lengths, initial);
        for _ in 1..9 {
            matrix.retune_if_quiet(&target, [0.0; 2]);
        }
        assert_eq!(matrix.lengths[0][0][0], initial[0][0][0]);
        assert_eq!(matrix.lengths[1][2][0], initial[1][2][0]);
        matrix.retune_if_quiet(&target, [0.0; 2]);
        assert_eq!(matrix.lengths, stereo_layout(target));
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
        let mut matrix = LateMatrix::initialize(lengths, None);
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
            let mut matrix = LateMatrix::initialize(lengths, None);
            for _ in 0..12 {
                matrix.process([1.0, -0.25], 0.001, 1.0, topology);
            }
            matrix = LateMatrix::initialize(lengths, Some(&mut matrix));
            for _ in 0..24 {
                assert_eq!(matrix.process([0.0; 2], 0.001, 1.0, topology), [0.0; 2]);
            }
        }
    }
}
