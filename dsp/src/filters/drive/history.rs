//! Carry a direct-form section through cutoff changes. The input and
//! feedback histories still drive the original nonlinear sample loop.
use super::Shape;
use crate::filters::{
    Coefficients,
    direct::Direct,
    retune::{Transition, Tuning, upstream_gain},
};

#[derive(Debug, Clone, Copy)]
pub(super) struct Levels {
    trim: f64,
    output: f64,
    cascade: f64,
    ceiling: f64,
}

impl Levels {
    pub(super) fn x(shape: &Shape) -> Self {
        match *shape {
            Shape::Resonant {
                input,
                drive,
                compensation,
            } => Self {
                // A feedback sample has already passed through drive.
                // Do not boost it again when drive goes up.
                trim: drive.recip(),
                output: compensation.recip(),
                cascade: input * drive / compensation,
                ceiling: 1.,
            },
            Shape::Limit(ceiling) => Self {
                ceiling,
                trim: 1.0,
                output: 1.0,
                cascade: 1.0,
            },
            Shape::Notch(gain) => Self {
                trim: 1.0,
                output: 1.0,
                cascade: gain,
                ceiling: 1.,
            },
        }
    }

    pub(super) fn z(trim: f64, clip: f64) -> Self {
        Self {
            trim,
            output: clip.recip(),
            cascade: clip.recip(),
            ceiling: 1.,
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct History(Option<(Tuning, Levels)>);

impl History {
    #[inline]
    pub(super) fn prepare<const N: usize>(
        &mut self,
        tuning: Tuning,
        levels: Levels,
        stages: &mut [Direct; N],
        mixes: &[f64],
    ) -> Coefficients {
        let next = tuning.coefficients();
        let Some((previous, old)) = self.0.replace((tuning, levels)) else {
            return next;
        };
        // With XHighpass at full Freq, Nuke can close the limiter.
        // Clipping one output while retaining the other turns the next
        // opening into a kick, even if the poles have not moved.
        if levels.ceiling < old.ceiling || (old.ceiling == 0.0 && levels.ceiling > 0.0) {
            let limit = old.ceiling.min(levels.ceiling);
            for stage in &mut *stages {
                stage.limit_history(limit);
            }
        }
        if previous == tuning {
            return next;
        }

        let before = previous.coefficients();
        let change = Transition::new(previous, tuning);
        let trim = (levels.trim / old.trim).min(1.0);
        let mut gain = change.gain() * ((old.output / levels.output).min(1.0) * trim);
        debug_assert_eq!(stages.len(), mixes.len() + 1);
        // At most one stage is partially engaged. The full stages have
        // identical gain. Keep multiplying in cascade order for exact tails.
        let full = (old.cascade / levels.cascade).min(1.);
        for (stage, &wet) in stages[1..].iter_mut().zip(mixes).rev() {
            stage.remap(before, next, |channels| change.apply(channels, gain));
            if wet == 1. {
                gain *= full;
            } else if wet > 0. {
                gain *= upstream_gain(old.cascade, levels.cascade, wet);
            }
        }
        stages[0].remap(before, next, |channels| change.apply(channels, gain));
        next
    }
}
