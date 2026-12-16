//! Carry a direct-form section through cutoff changes. The input and
//! feedback histories still drive the original nonlinear sample loop.
use super::Shape;
use crate::filters::{
    Coefficients,
    limits::Direct,
    retune::{Transition, Tuning},
};

#[derive(Debug, Clone, Copy)]
pub(super) struct Levels {
    trim: f64,
    output: f64,
    cascade: f64,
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
            },
            Shape::Limit(_) => Self {
                trim: 1.0,
                output: 1.0,
                cascade: 1.0,
            },
            Shape::Notch(gain) => Self {
                trim: 1.0,
                output: 1.0,
                cascade: gain,
            },
        }
    }

    pub(super) fn z(trim: f64, clip: f64) -> Self {
        Self {
            trim,
            output: clip.recip(),
            cascade: clip.recip(),
        }
    }

    fn mixed(self, wet: f64) -> f64 {
        (1.0 - wet) + wet * self.cascade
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
                gain *= (old.mixed(wet) / levels.mixed(wet)).min(1.0);
            }
        }
        next
    }
}
