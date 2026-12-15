//! Low- and high-pass banks, first-difference shaping and moving biquads.
use super::{CoefficientRamp, Coefficients, Lowpass, Response, Section, limits::Direct};
use crate::ramp::Ramp;

type Frame = [f64; 2];

#[derive(Debug)]
pub struct Tuning<const N: usize>([Coefficients; N]);
impl<const N: usize> Tuning<N> {
    pub fn new<R: Response>(frequency: f64, resonance: [f64; N]) -> Self {
        Self(resonance.map(|q| Coefficients::tune::<R>(frequency, q)))
    }
}

#[derive(Debug, Default)]
pub struct Cut([Section; 3]);
impl Cut {
    pub fn process(&mut self, mut input: Frame, tuning: Option<&Tuning<3>>) -> Frame {
        let Some(tuning) = tuning else {
            // The bypass in BiquadHiLo clears only the first section.
            self.0[0] = Section::default();
            return input;
        };
        for (section, coefficients) in self.0.iter_mut().zip(tuning.0) {
            input = section.filter(input, coefficients);
            // Uneven blocks at opposing cutoffs can reinforce either bank.
            // Limit each integrator pair before the next sample feeds it back.
            section.bound::<16>();
        }
        input
    }
}

#[derive(Debug, Default)]
pub struct Slew {
    sections: [Direct; 4],
    previous: [Frame; 3],
}

impl Slew {
    pub fn process(&mut self, mut frame: Frame, tuning: &Tuning<4>, levels: [f64; 3]) -> Frame {
        for (i, level) in levels.into_iter().enumerate() {
            if level <= 0.0 {
                break;
            }
            let filtered = self.sections[i].filter(frame, tuning.0[i]);
            self.sections[i].bound::<4096>();
            let slope = std::array::from_fn(|ch| {
                (filtered[ch] - self.previous[i][ch]) * std::f64::consts::LN_10
            });
            self.previous[i] = filtered;
            frame = crate::math::mix(frame, slope, level);
        }
        if levels[0] > 0.0 {
            let final_low = self.sections[3].filter(frame, tuning.0[3]);
            self.sections[3].bound::<4096>();
            frame = crate::math::mix(frame, final_low, levels[0]);
        }
        frame.map(|x| x.clamp(-1.0, 1.0))
    }
}

/// One stage of a ramped stereo cascade. Each effect chooses whether
/// to limit the integrators after a sample.
#[derive(Debug, Default)]
pub struct RampedSection {
    coefficients: CoefficientRamp,
    section: Section,
}

impl RampedSection {
    /// Start at the first response and ramp between later block targets.
    pub fn retune(&mut self, target: Coefficients) {
        self.coefficients.retune(target);
    }

    /// Ramp from zero on the first block and from the last target thereafter.
    pub(super) fn ramp_from_zero(&mut self, target: Coefficients) {
        self.coefficients
            .retune_from(target, Coefficients::default());
    }

    pub(crate) fn scale_history(&mut self, gain: f64) {
        for channel in &mut self.section.history {
            channel.z1 *= gain;
            channel.z2 *= gain;
        }
    }

    /// Clear signal history without discarding the coefficient ramp.
    pub fn clear(&mut self) {
        self.section = Section::default();
    }

    #[inline]
    pub fn filter(&mut self, frame: Frame, ramp: Ramp) -> Frame {
        self.section.filter(frame, self.coefficients.at(ramp))
    }

    #[inline]
    pub fn bound<const LIMIT: u16>(&mut self) {
        self.section.bound::<LIMIT>();
    }
}

/// The seven low-pass stages in Isolator2 and Isolator3.
#[derive(Debug, Default)]
pub struct IsolatorBank([RampedSection; 7]);

impl IsolatorBank {
    pub fn tune(&mut self, cutoff: f64, boost: f64) {
        for (stage, q) in self.0.iter_mut().zip(super::limits::SEVEN) {
            stage.ramp_from_zero(Coefficients::tune::<Lowpass>(cutoff, q * boost));
        }
    }

    #[inline]
    pub fn filter(&mut self, mut frame: Frame, ramp: Ramp) -> Frame {
        for stage in &mut self.0 {
            // Both endpoints are low-pass (or zero at startup). Only the
            // first numerator coefficient needs to be interpolated.
            let CoefficientRamp { start, end, .. } = &stage.coefficients;
            let gain = ramp.between(start.feedforward[0], end.feedforward[0]);
            let coefficients = Coefficients {
                feedforward: [gain, 2.0 * gain, gain],
                feedback: std::array::from_fn(|i| ramp.between(start.feedback[i], end.feedback[i])),
            };
            frame = stage.section.filter(frame, coefficients);
        }
        frame
    }

    #[inline]
    pub fn bound<const LIMIT: u16>(&mut self) {
        for stage in &mut self.0 {
            stage.bound::<LIMIT>();
        }
    }
}

/// The six ultrasonic filters are interleaved with each amp's own nonlinear stages.
#[derive(Debug, Default)]
pub struct AmpUltrasonic {
    coefficients: [Coefficients; 6],
    stages: [Section; 6],
}

impl AmpUltrasonic {
    pub fn tune(&mut self, cutoff: f64) {
        // The amps omit the fifth resonance of the seven-section bank.
        let [a, b, c, d, _, e, f] = super::limits::SEVEN;
        self.coefficients = [a, b, c, d, e, f].map(|q| Coefficients::tune::<Lowpass>(cutoff, q));
    }

    #[inline]
    pub fn stage(&mut self, index: usize, input: Frame) -> Frame {
        let stage = &mut self.stages[index];
        let frame = stage.filter(input, self.coefficients[index]);
        stage.bound::<64>();
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::{AmpUltrasonic, Coefficients, Lowpass, RampedSection};
    use crate::ramp;

    #[test]
    fn isolator_matches_full_interpolation_from_startup_in_both_directions() {
        let mut bank = super::IsolatorBank::default();
        let mut reference: [RampedSection; 7] = Default::default();
        for (cutoff, boost) in [(0.4999, 1.0), (0.00025, 2.0), (0.193, 1.25)] {
            bank.tune(cutoff, boost);
            for (stage, tuned) in reference.iter_mut().zip(&bank.0) {
                stage.coefficients = tuned.coefficients;
            }
            for (_, _, step) in ramp::frames(&mut [0.0; 127], &mut [0.0; 127]) {
                let input = [0.75, -0.123];
                let expected = reference
                    .iter_mut()
                    .fold(input, |frame, stage| stage.filter(frame, step));
                assert_eq!(
                    bank.filter(input, step).map(f64::to_bits),
                    expected.map(f64::to_bits)
                );
            }
        }
    }

    #[test]
    fn both_startup_policies_reach_the_first_target() {
        let target = Coefficients::tune::<Lowpass>(0.2, 1.0);
        let mut immediate = RampedSection::default();
        let mut fading = RampedSection::default();
        immediate.retune(target);
        fading.ramp_from_zero(target);
        let mut left = [0.0; 2];
        let mut right = [0.0; 2];
        let mut steps = ramp::frames(&mut left, &mut right);
        let (_, _, first) = steps.next().expect("first frame");
        assert_eq!(
            immediate.coefficients.at(first).feedforward,
            target.feedforward
        );
        assert_eq!(
            fading.coefficients.at(first).feedforward,
            target.feedforward.map(|x| x * 0.5)
        );
        let (_, _, last) = steps.next().expect("last frame");
        assert_eq!(fading.coefficients.at(last).feedback, target.feedback);
        immediate.retune(Coefficients::default());
        immediate.retune(target);
        assert_eq!(
            immediate.coefficients.at(first).feedback,
            target.feedback.map(|x| x * 0.5)
        );
    }

    #[test]
    fn clearing_history_preserves_the_previous_coefficient_target() {
        let mut stage = RampedSection::default();
        let first = Coefficients::tune::<Lowpass>(0.1, 0.5);
        let second = Coefficients::tune::<Lowpass>(0.2, 1.0);
        stage.retune(first);
        for (_, _, step) in ramp::frames(&mut [0.0], &mut [0.0]) {
            stage.filter([1.0, -1.0], step);
        }
        stage.clear();
        stage.retune(second);
        let mut left = [0.0; 2];
        let mut right = [0.0; 2];
        let mut steps = ramp::frames(&mut left, &mut right);
        let (_, _, halfway) = steps.next().expect("first frame");
        let gain = 0.5 * first.feedforward[0] + 0.5 * second.feedforward[0];
        assert_eq!(stage.filter([1.0, 0.0], halfway), [gain, 0.0]);
        let (_, _, last) = steps.next().expect("second frame");
        assert_eq!(stage.coefficients.at(last).feedback, second.feedback);
    }

    #[test]
    fn amp_tail_uses_the_last_two_resonances_and_independent_histories() {
        let mut filters = AmpUltrasonic::default();
        filters.tune(0.2);
        for (stage, q) in [(4, 0.52972649), (5, 0.50316379)] {
            let gain = Coefficients::tune::<Lowpass>(0.2, q).feedforward[0];
            assert_eq!(filters.stage(stage, [1.0, 0.0]), [gain, 0.0]);
        }
        filters.tune(0.3);
        let [left, right] = filters.stage(4, [0.0, 0.0]);
        assert_ne!(left, 0.0);
        assert_eq!(right, 0.0);
    }
}
