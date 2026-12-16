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
    pub(super) fn prepare(
        &mut self,
        tuning: Tuning,
        levels: Levels,
        stages: &mut [Direct],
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
        for (index, stage) in stages.iter_mut().enumerate().rev() {
            stage.remap(before, next, |state| change.apply(state, gain));
            // A partially mixed section amplifies earlier tails by only
            // its share of the return. A bypassed section contributes none.
            if index > 0 {
                let wet = mixes[index - 1];
                gain *= upstream_gain(old.cascade, levels.cascade, wet);
            }
        }
        next
    }
}
