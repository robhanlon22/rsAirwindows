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

/// BiquadHiLo uses three consecutive sections. ConsoleX inserts one
/// between each pair of nonlinear stages. Both need the same pole
/// transfer and a fade at the dry end of each independent section.
#[derive(Debug)]
pub struct Cut<const N: usize = 3> {
    sections: [MovingSection; N],
    tuning: Option<Tuning<N>>,
    idle: stages::DampedIdle,
    enabled: bool,
    amount: f64,
    rate: f64,
    fade: crate::ramp::Switch,
    frequency: f64,
    sweep: crate::ramp::Control,
}

impl<const N: usize> Default for Cut<N> {
    fn default() -> Self {
        Self {
            sections: std::array::from_fn(|_| MovingSection::default()),
            tuning: None,
            idle: Default::default(),
            enabled: false,
            amount: 0.,
            rate: 44100.,
            fade: Default::default(),
            frequency: 0.,
            sweep: Default::default(),
        }
    }
}

impl Cut<3> {
    /// Prepare an already designed bank at the reference rate.
    pub fn prepare(&mut self, tuning: Option<Tuning<3>>, frames: usize, quiet: [usize; 2]) {
        self.observe(tuning.is_some(), frames, quiet);
        if let Some(next) = tuning {
            self.retune(next);
        }
    }

    pub fn prepare_at(
        &mut self,
        frequency: Option<f64>,
        frames: usize,
        quiet: [usize; 2],
        rate: f64,
    ) {
        self.observe(frequency.is_some(), frames, quiet);
        self.target(frequency, rate);
    }

    /// Retire a fully bypassed bank at the original deadline while
    /// following the endpoint frequency through its outgoing fade.
    pub fn prepare_weighted(
        &mut self,
        frequency: f64,
        mix: f64,
        frames: usize,
        quiet: [usize; 2],
        rate: f64,
    ) {
        self.observe(mix > 0., frames, quiet);
        self.target_weighted(frequency, mix, rate);
    }

    fn observe(&mut self, active: bool, frames: usize, quiet: [usize; 2]) {
        self.enabled = active;
        self.amount = f64::from(active);
        match self.idle.advance(active, frames, quiet) {
            stages::Resume::Reset => self.sections = Default::default(),
            stages::Resume::Release(missed) => {
                for stage in &mut self.sections[1..] {
                    stage.release(missed);
                }
            }
            stages::Resume::Hold => {}
        }
    }
}

impl<const N: usize> Cut<N> {
    pub(crate) fn target(&mut self, frequency: Option<f64>, rate: f64) {
        self.enabled = frequency.is_some();
        self.amount = f64::from(self.enabled);
        self.rate = rate;
        if let Some(frequency) = frequency {
            self.frequency = frequency;
        }
        self.settle();
    }

    pub(crate) fn settle(&mut self) {
        // Later console sections may receive exact silence from a gate.
        for stage in &mut self.sections {
            for state in &mut stage.state.history {
                state.settle();
            }
        }
    }

    /// Console controls still specify a corner at their dry endpoint.
    /// Track it through the fade to avoid a different path one ULP away.
    pub(crate) fn target_weighted(&mut self, frequency: f64, mix: f64, rate: f64) {
        self.target(Some(frequency), rate);
        self.amount = mix;
    }

    #[inline]
    fn retune(&mut self, next: Tuning<N>) {
        for (section, coefficients) in self.sections.iter_mut().zip(next.0) {
            section.retune(coefficients);
        }
        self.tuning = Some(next);
    }

    /// Recompute only while the cutoff is moving. Keep the last audible
    /// tuning during a fade to bypass, including a mid-ramp reversal.
    #[inline]
    pub fn process_swept<R: Response>(&mut self, input: Frame, q: [f64; N]) -> Frame {
        self.sweep_to::<R>(q);
        self.process(input)
    }

    #[inline]
    fn sweep_to<R: Response>(&mut self, q: [f64; N]) {
        if self.enabled && (self.amount > 0. || self.tuning.is_some()) {
            let previous = self.sweep.current();
            let frequency = self.sweep.at_rate(self.frequency, self.rate);
            if previous != Some(frequency) || self.tuning.is_none() {
                let k = (std::f64::consts::PI * frequency).tan();
                self.retune(Tuning(q.map(|res| Coefficients::from_warped::<R>(k, res))));
            }
        }
    }

    /// ConsoleX distributes individual cuts around the nonlinear stages.
    /// All follow the same physical cutoff and fade, once per tick.
    #[inline]
    pub(crate) fn advance_sections<R: Response>(&mut self, q: [f64; N]) -> f64 {
        self.sweep_to::<R>(q);
        let mix = self.fade.toward(self.amount, self.rate);
        if mix == 0. && self.tuning.take().is_some() {
            // Each section was previously the first of a separate cut.
            // Clear all three histories only after their fade reaches dry.
            self.sections = std::array::from_fn(|_| MovingSection::default());
            self.sweep = Default::default();
        }
        mix
    }

    #[inline]
    pub(crate) fn section(&mut self, index: usize, input: Frame, mix: f64) -> Frame {
        if mix == 0. {
            return input;
        }
        let Some(tuning) = &self.tuning else {
            return input;
        };
        let stage = &mut self.sections[index].state;
        let wet = stage.filter(input, tuning.0[index]);
        stage.bound::<16>();
        crate::math::mix(input, wet, mix)
    }

    #[inline]
    pub fn process(&mut self, mut input: Frame) -> Frame {
        let mix = self.fade.toward(self.amount, self.rate);
        if mix == 0. {
            // The original resets just the first section. Finish the
            // outgoing response before discarding that history.
            if self.tuning.take().is_some() {
                if let Some(first) = self.sections.first_mut() {
                    *first = MovingSection::default();
                }
                self.sweep = Default::default();
            }
            return input;
        }
        let dry = input;
        if let Some(tuning) = &self.tuning {
            for (section, coefficients) in self.sections.iter_mut().zip(tuning.0) {
                input = section.state.filter(input, coefficients);
                section.state.bound::<16>();
            }
        }
        crate::math::mix(dry, input, mix)
    }
}

/// Leave room for reconstruction of the clipped waveform. For a sine
/// with peak A > 1 the clipped fundamental is
/// 2/π · (A asin(1/A) + sqrt(1 - 1/A²)). Hard clipping alone can put
/// this component above unity. The host ceiling would clip it again
/// after conversion, folding harmonics into the audible band.
#[derive(Debug, Default)]
struct ClipHeadroom(f64);

impl ClipHeadroom {
    #[inline]
    fn apply(&mut self, input: f64, wet: f64) -> f64 {
        // Use the preceding peak, leaving the initial clip intact.
        // One quarter millisecond at the fixed 96 kHz design rate.
        const RELEASE: f64 = 0.9591894571091382; // exp(-1/24)
        let excess = self.0;
        let next = (excess * RELEASE).max(input.abs() - 1.);
        self.0 = if next < f64::EPSILON { 0. } else { next };
        let clipped = input.clamp(-1., 1.);
        if excess == 0. {
            return clipped;
        }
        // Approximate the reciprocal of that fundamental within
        // 0.014 dB. The square-wave limit of the gain is π/4.
        let x = excess * (3.75 + 1.25 * excess);
        let limit = std::f64::consts::FRAC_PI_4;
        let gain = limit + (1. - limit) / (1. + x);
        clipped * (1. - wet * (1. - gain))
    }
}

#[derive(Debug, Default)]
pub struct Slew {
    headroom: [ClipHeadroom; 2],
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
        if count == 0 {
            self.headroom = Default::default();
        }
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
        let trim = std::f64::consts::LN_10;
        let levels = self.levels;
        for (i, level) in levels
            .into_iter()
            .take(self.depth.active_count())
            .enumerate()
        {
            let filtered = self.sections[i].filter(frame, self.tuning[i]);
            self.sections[i].bound::<4096>();
            let slope = std::array::from_fn(|ch| (filtered[ch] - self.previous[i][ch]) * trim);
            self.previous[i] = filtered;
            frame = crate::math::mix(frame, slope, level);
        }
        if levels[0] > 0.0 {
            let final_low = self.sections[3].filter(frame, self.tuning[3]);
            self.sections[3].bound::<4096>();
            frame = crate::math::mix(frame, final_low, levels[0]);
        }
        std::array::from_fn(|ch| self.headroom[ch].apply(frame[ch], levels[0]))
    }
}

/// One stage of a ramped stereo cascade. Each effect chooses whether
/// to limit the integrators after a sample.
#[derive(Debug, Default, Clone)]
pub struct RampedSection {
    coefficients: CoefficientRamp,
    section: MovingSection,
}

impl RampedSection {
    /// Start at the first response and ramp between later block targets.
    pub fn retune(&mut self, target: Coefficients) {
        self.coefficients.retune(target);
    }

    /// Track a moving target during a physical-time transition. Restart
    /// from the last audible response only on a new discrete edit.
    pub fn retarget(&mut self, target: Coefficients, restart: Option<Ramp>) {
        if !self.coefficients.initialized {
            self.retune(target);
            return;
        }
        if let Some(previous) = restart {
            self.coefficients.start = self.coefficients.at(previous);
        }
        self.coefficients.end = target;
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
    /// Lower both integrator coordinates of every section together.
    pub fn attenuate(&mut self, factor: f64) {
        for stage in &mut self.0.stages {
            stage.attenuate(factor);
        }
    }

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
    cutoff: f64,
    coefficients: [Coefficients; 6],
    stages: [MovingSection; 6],
}

impl AmpUltrasonic {
    pub fn tune(&mut self, cutoff: f64) {
        // A gain or blend edit can leave this entire bank unchanged.
        // Amp cutoffs are strictly positive, so reset also invalidates it.
        if self.cutoff == cutoff {
            return;
        }
        self.cutoff = cutoff;
        // The amps omit the fifth resonance of the seven-section bank.
        let [a, b, c, d, _, e, f] = super::limits::SEVEN;
        let warped = (std::f64::consts::PI * cutoff).tan();
        self.coefficients =
            [a, b, c, d, e, f].map(|q| Coefficients::from_warped::<Lowpass>(warped, q));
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
    fn clipped_peaks_leave_only_the_needed_reconstruction_margin() {
        let mut ceiling = super::ClipHeadroom::default();
        // A full-scale signal that never exceeds unity is bit-exact.
        for x in [-1., -0.23, 0., 0.5, 1.] {
            assert_eq!(ceiling.apply(x, 1.), x);
        }
        for i in 0..=512 {
            let peak = (f64::from(i) * 0.01).exp();
            let mut clip = super::ClipHeadroom::default();
            assert_eq!(clip.apply(peak, 1.), 1.);
            let gain = -clip.apply(-peak, 1.);
            let angle = (1. / peak).asin();
            let fundamental = std::f64::consts::FRAC_2_PI * (angle * peak + angle.cos());
            assert!((20. * (gain * fundamental).log10()).abs() < 0.014);
        }
        // An 8.75 dB overload followed by a quiet passage recovers
        // monotonically to within .01% in 2.5 ms (240 design ticks).
        assert_eq!(ceiling.apply(2.74, 1.), 1.);
        let mut gain = 0.;
        for _ in 0..240 {
            let next = ceiling.apply(0.125, 1.) * 8.;
            assert!(next >= gain && next <= 1.);
            gain = next;
        }
        assert!(gain > 0.9999);
        assert_eq!(ceiling.apply(-0.75, 0.), -0.75);
    }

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
