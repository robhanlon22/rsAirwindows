//! Three driven band-pass sections used by Parametric, BiquadStack and Console X.
//! The caller owns the frequency mapping, automation and history limits.
use super::{Bandpass, Coefficients, MovingSection, Section, feedback::Swept, limits::THREE};

#[derive(Debug, Default, Clone, Copy)]
#[must_use]
pub struct Tuning {
    level: f64,
    drive: f64,
    coefficients: [Coefficients; 3],
}

impl Tuning {
    #[inline]
    pub fn new(frequency: f64, drive: f64, resonance: f64) -> Self {
        let q = 0.5 + drive * 0.5 + frequency.sqrt() - (1.0 - (1.0 - resonance).powf(2.0))
            + 0.5
            + drive * 0.5;
        let level = drive * 2.0 - 1.0;
        let warped = (std::f64::consts::PI * frequency).tan();
        Self {
            level: if level > 0.0 { level * 2.0 } else { level },
            drive,
            coefficients: THREE
                .map(|scale| Coefficients::from_warped::<Bandpass>(warped, q * scale)),
        }
    }
}

/// Mix a parallel EQ return without limiting the direct signal. Preserve
/// the full 8x nominal boost of the three-stage filter. Increasing Wet
/// still scales the return linearly during a resonant overload.
#[inline]
pub fn mix(input: [f64; 2], bands: [f64; 2], wet: f64) -> [f64; 2] {
    std::array::from_fn(|ch| input[ch] + crate::clip::soft_limit(bands[ch], 8.0) * wet)
}

#[derive(Debug, Default)]
pub struct Band {
    stages: [MovingSection; 3],
}

impl Band {
    /// Move each section's residuals at the rate its poles change.
    /// Drive also affects Q, even when the frequency stays fixed.
    #[inline]
    pub fn retune(&mut self, tuning: &Tuning) {
        for (stage, coefficients) in self.stages.iter_mut().zip(tuning.coefficients) {
            stage.retune(coefficients);
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2], tuning: &Tuning) -> [f64; 2] {
        self.process_bounded::<0>(input, tuning)
    }

    /// Each section emits its unmodified output before bounding the
    /// history. No later section consults this history until the next tick.
    #[inline]
    pub(crate) fn process_bounded<const LIMIT: u16>(
        &mut self,
        input: [f64; 2],
        tuning: &Tuning,
    ) -> [f64; 2] {
        let stages = self
            .stages
            .iter_mut()
            .map(|s| &mut s.state)
            .zip(tuning.coefficients);
        process::<LIMIT>(input, tuning.level, tuning.drive, stages)
    }

    pub fn bound<const LIMIT: u16>(&mut self) {
        for stage in &mut self.stages {
            stage.state.bound::<LIMIT>();
        }
    }
}

/// ConsoleX keeps the current coefficients between calls, including
/// while another band or the fader is moving.
#[derive(Debug, Default)]
pub(crate) struct SweptBand {
    stages: [Swept; 3],
    level: f64,
    drive: f64,
}

impl SweptBand {
    #[inline]
    pub(crate) fn retune(&mut self, tuning: Tuning) {
        self.level = tuning.level;
        self.drive = tuning.drive;
        for (stage, coefficients) in self.stages.iter_mut().zip(tuning.coefficients) {
            stage.retune(coefficients);
        }
    }

    #[inline]
    pub(crate) fn process<const LIMIT: u16>(&mut self, input: [f64; 2]) -> [f64; 2] {
        let stages = self
            .stages
            .iter_mut()
            .map(|s| (&mut s.state, s.coefficients));
        process::<LIMIT>(input, self.level, self.drive, stages)
    }
}

#[inline]
fn process<'a, const LIMIT: u16>(
    input: [f64; 2],
    level: f64,
    drive: f64,
    stages: impl Iterator<Item = (&'a mut Section, Coefficients)>,
) -> [f64; 2] {
    let mut frame = input.map(|x| x * level.abs());
    for (stage, coefficients) in stages {
        frame = std::array::from_fn(|ch| {
            let x = frame[ch];
            let driven = coefficients.driven_bandpass(x, drive);
            let sample = stage.history[ch].bandpass(x, driven);
            if LIMIT != 0 {
                stage.history[ch].bound::<LIMIT>();
            }
            sample
        });
    }
    frame.map(|x| {
        let out = x * level;
        if level > 1.0 { out * level } else { out }
    })
}

#[test]
fn bounding_a_section_after_emission_preserves_the_signal_and_next_history() {
    let mut after = Band::default();
    let mut within = Band::default();
    for tick in 0..1024 {
        let phase = f64::from(tick) * 0.29;
        let tuning = Tuning::new(0.003 + 0.17 * phase.sin().abs(), 0.88, 0.15);
        let x = if tick % 4 == 1 {
            [1.6e8, -1.3e6]
        } else {
            [phase.cos(), phase.sin()]
        };
        after.retune(&tuning);
        within.retune(&tuning);
        let reference = after.process(x, &tuning);
        after.bound::<16>();
        let actual = within.process_bounded::<16>(x, &tuning);
        assert_eq!(reference.map(f64::to_bits), actual.map(f64::to_bits));
    }
}
