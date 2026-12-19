//! Low- and high-pass banks, first-difference shaping and moving biquads.
use super::{
    CoefficientRamp, Coefficients, Lowpass, MovingSection, Response, integrator, limits::Direct,
};
use crate::{ramp::Ramp, stages};

type Frame = [f64; 2];

#[derive(Debug)]
pub struct Tuning<const N: usize>([Coefficients; N]);
impl<const N: usize> Tuning<N> {
    pub fn new<R: Response>(frequency: f64, resonance: [f64; N]) -> Self {
        Self(resonance.map(|q| Coefficients::tune::<R>(frequency, q)))
    }
}

#[derive(Debug, Default)]
pub struct Cut {
    sections: [MovingSection; 3],
    tuning: Option<Tuning<3>>,
    idle: stages::DampedIdle,
}
impl Cut {
    pub fn prepare(&mut self, tuning: Option<Tuning<3>>, frames: usize, quiet: [usize; 2]) {
        match self.idle.advance(tuning.is_some(), frames, quiet) {
            stages::Resume::Reset => self.sections = Default::default(),
            stages::Resume::Release(missed) => {
                for stage in &mut self.sections[1..] {
                    stage.release(missed);
                }
            }
            stages::Resume::Hold => {
                // BiquadHiLo clears just the first section on a brief bypass.
                if self.tuning.is_some() && tuning.is_none() {
                    self.sections[0] = MovingSection::default();
                }
            }
        }
        if let Some(next) = &tuning {
            for (stage, coefficients) in self.sections.iter_mut().zip(next.0) {
                stage.retune(coefficients);
            }
        }
        self.tuning = tuning;
    }
    pub fn process(&mut self, mut input: Frame) -> Frame {
        if let Some(tuning) = &self.tuning {
            for (section, coefficients) in self.sections.iter_mut().zip(tuning.0) {
                input = section.state.filter(input, coefficients);
                section.state.bound::<16>();
            }
        }
        input
    }
}

#[derive(Debug, Default)]
pub struct Slew {
    depth: stages::DampedDepth<3, 2>,
    silence: stages::StereoSilence,
    sections: [Direct; 4],
    tuning: [Coefficients; 4],
    levels: [f64; 3],
    previous: [Frame; 3],
}

impl Slew {
    /// Bright selects the active stages for the entire block.
    pub fn prepare(&mut self, tuning: &Tuning<4>, levels: [f64; 3], input: [&[f64]; 2]) {
        let count = stages::count(&levels);
        let quiet = self.silence.count_block(input);
        let release = self.depth.advance(count, input[0].len(), quiet, |i| {
            self.previous[i] = [0.; 2];
            self.sections[i] = Direct::default();
            // The final low-pass follows the first differentiator.
            if i == 0 {
                self.sections[3] = Direct::default();
            }
        });
        if let Some((idle, missed)) = release {
            for i in idle {
                let gains = self.sections[i].release(self.tuning[i], missed);
                // Decaying just the filter would create a false slope.
                for (sample, gain) in self.previous[i].iter_mut().zip(gains) {
                    if gain < 1. {
                        *sample = crate::noise::flush_tiny(*sample * gain);
                    }
                }
                if i == 0 {
                    self.sections[3].release(self.tuning[3], missed);
                }
            }
        }
        // A direct-form filter stores samples at the previous cutoff.
        // Transfer their residuals before using the new poles. The first
        // difference still needs the actual preceding output.
        // Moving Mute while a stage is dry must leave its history and
        // last active cutoff together. Section 3 follows section 0.
        for i in (0..count).chain((count > 0).then_some(3)) {
            let previous = self.tuning[i];
            let next = tuning.0[i];
            if previous.feedforward[0] != 0. {
                self.sections[i].retune(previous, next, 1.);
            }
            self.tuning[i] = next;
        }
        self.levels = levels;
    }

    pub fn process(&mut self, mut frame: Frame) -> Frame {
        let levels = self.levels;
        for (i, level) in levels
            .into_iter()
            .take(self.depth.active_count())
            .enumerate()
        {
            let filtered = self.sections[i].filter(frame, self.tuning[i]);
            self.sections[i].bound::<4096>();
            let slope = std::array::from_fn(|ch| {
                (filtered[ch] - self.previous[i][ch]) * std::f64::consts::LN_10
            });
            self.previous[i] = filtered;
            frame = crate::math::mix(frame, slope, level);
        }
        if levels[0] > 0.0 {
            let final_low = self.sections[3].filter(frame, self.tuning[3]);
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
    section: MovingSection,
}

impl RampedSection {
    /// Start at the first response and ramp between later block targets.
    pub fn retune(&mut self, target: Coefficients) {
        self.coefficients.retune(target);
    }

    pub(super) fn attenuate(&mut self, gain: f64) {
        for z in &mut self.section.state.history {
            z.z1 *= gain;
            z.z2 *= gain;
        }
    }

    pub(super) fn release(&mut self, quiet: [usize; 2]) {
        self.section.release(quiet);
    }

    /// Clear signal history without discarding the coefficient ramp.
    pub fn clear(&mut self) {
        self.section = MovingSection::default();
    }

    #[inline]
    pub fn filter(&mut self, frame: Frame, ramp: Ramp) -> Frame {
        self.filter_with(frame, ramp, |_, _| {})
    }

    /// Apply the effect's input-dependent drive to the numerator only.
    /// Both channels use the same poles and update their history together.
    #[inline]
    pub fn filter_with(
        &mut self,
        frame: Frame,
        ramp: Ramp,
        drive: impl Fn(f64, &mut [f64; 3]),
    ) -> Frame {
        let coefficients = self.coefficients.at(ramp);
        if ramp.partial_end {
            self.coefficients.end = coefficients;
        }
        self.section.retune(coefficients);
        std::array::from_fn(|i| {
            let mut driven = coefficients;
            drive(frame[i], &mut driven.feedforward);
            self.section.state.history[i].filter(frame[i], driven)
        })
    }

    #[inline]
    pub fn bound<const LIMIT: u16>(&mut self) {
        self.section.state.bound::<LIMIT>();
    }
}

/// The seven low-pass stages in Isolator2 and Isolator3.
#[derive(Debug, Default)]
pub struct IsolatorBank(integrator::Bank<7>);

impl IsolatorBank {
    pub fn tune(&mut self, cutoff: f64, boost: f64) {
        self.0.tune(
            cutoff,
            super::limits::SEVEN.map(|q| q * boost),
            integrator::Pass::Low,
        );
    }

    #[inline]
    pub fn filter(&mut self, frame: Frame, ramp: Ramp) -> Frame {
        self.0.cascade(frame, ramp)
    }

    #[inline]
    pub fn bound<const LIMIT: u16>(&mut self) {
        for stage in &mut self.0.stages {
            stage.bound::<LIMIT>();
        }
    }
}

/// The six ultrasonic filters are interleaved with each amp's own nonlinear stages.
#[derive(Debug, Default)]
pub struct AmpUltrasonic {
    coefficients: [Coefficients; 6],
    stages: [MovingSection; 6],
}

impl AmpUltrasonic {
    pub fn tune(&mut self, cutoff: f64) {
        // The amps omit the fifth resonance of the seven-section bank.
        let [a, b, c, d, _, e, f] = super::limits::SEVEN;
        self.coefficients = [a, b, c, d, e, f].map(|q| Coefficients::tune::<Lowpass>(cutoff, q));
        for (stage, coefficients) in self.stages.iter_mut().zip(self.coefficients) {
            stage.retune(coefficients);
        }
    }

    #[inline]
    pub fn stage(&mut self, index: usize, input: Frame) -> Frame {
        let stage = &mut self.stages[index].state;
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
    fn fixed_isolator_matches_the_original_seven_biquads() {
        for (cutoff, boost) in [(0.4999, 1.0), (0.00025, 2.0), (0.193, 1.25)] {
            let mut bank = super::IsolatorBank::default();
            bank.tune(cutoff, boost);
            let mut reference: [RampedSection; 7] = Default::default();
            for (stage, q) in reference.iter_mut().zip(crate::filters::limits::SEVEN) {
                stage.retune(Coefficients::tune::<Lowpass>(cutoff, q * boost));
            }
            for (i, (_, step)) in ramp::mono_frames(&mut vec![0.; 8192]).enumerate() {
                let input = [if i == 0 { 1. } else { 0. }, (i as f64 * 0.017).sin() * 0.5];
                let actual = bank.filter(input, step);
                let expected = reference
                    .iter_mut()
                    .fold(input, |x, stage| stage.filter(x, step));
                for (x, y) in actual.into_iter().zip(expected) {
                    assert!((x - y).abs() < 1e-8, "{cutoff} {boost} {i}: {x} vs {y}");
                }
            }
        }
    }

    #[test]
    fn a_zero_target_still_starts_the_next_ramp() {
        let target = Coefficients::tune::<Lowpass>(0.2, 1.0);
        let mut stage = RampedSection::default();
        stage.retune(target);
        let mut left = [0.0; 2];
        let mut right = [0.0; 2];
        let mut steps = ramp::frames(&mut left, &mut right);
        let (_, _, first) = steps.next().expect("first frame");
        assert_eq!(stage.coefficients.at(first).feedforward, target.feedforward);
        stage.retune(Coefficients::default());
        stage.retune(target);
        assert_eq!(
            stage.coefficients.at(first).feedback,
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
