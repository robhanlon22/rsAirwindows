//! Six-stage late reflections. Feedback crosses to the opposite channel.

use super::{Banks, delay_banks, diffuse_six, reset_banks};
use std::array;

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
