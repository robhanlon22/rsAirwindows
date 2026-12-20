//! Carry both residual samples through a change in feedback coefficients.
//!
//! On silence z1' = z2 - b1*z1 and z2' = -b2*z1. For
//! a = b1/(1+b2) and s = sqrt(1-a²), use the coordinates
//! (z1, (z2-a*z1)/s). One sample then maps the two unit vectors to
//! (-a*b2, -s*b2) and (s, -a). These are orthogonal with lengths
//! |b2| and 1. Moving the poles cannot pump a silent section when
//! both delays are expressed in the new coordinates before the step.
use super::{Coefficients, Section};
use crate::biquad::TransposedState;

#[derive(Debug, Default, Clone)]
/// Last denominator of a filter whose state persists between blocks.
pub struct Feedback(Option<[f64; 2]>);

impl Feedback {
    pub(super) fn radius(&self) -> Option<f64> {
        self.0.map(super::pole_radius)
    }

    /// Only the denominator matters, including for nonlinear numerators.
    #[inline]
    pub fn retune(&mut self, coefficients: Coefficients, lanes: &mut [TransposedState]) {
        let next = coefficients.feedback;
        let Some(previous) = self.0.replace(next) else {
            return;
        };
        Self::transfer(previous, next, lanes);
    }

    /// Re-express both delays in the new pole coordinates without
    /// increasing the remaining energy of a silent response.
    #[inline]
    pub fn transfer(previous: [f64; 2], next: [f64; 2], lanes: &mut [TransposedState]) {
        if same_poles(previous, next) {
            return;
        }
        let from = Coordinates::new(previous);
        let to = Coordinates::new(next);
        from.transfer(to, previous, next, lanes);
    }
}

// Mixing equal endpoints in an ordinary ramp can move the result
// by one or two rounding units. Leave the fixed response intact.
#[inline]
fn same_poles(previous: [f64; 2], next: [f64; 2]) -> bool {
    (previous[0] - next[0]).abs() <= 2.0 * f64::EPSILON
        && (previous[1] - next[1]).abs() <= 2.0 * f64::EPSILON
}

#[derive(Debug, Clone, Copy)]
struct Coordinates {
    axis: f64,
    normal: f64,
}

impl Coordinates {
    #[inline]
    fn new([b1, b2]: [f64; 2]) -> Self {
        let axis = b1 / (1.0 + b2);
        let normal = (1.0 - axis * axis).max(0.0).sqrt();
        Self { axis, normal }
    }

    #[inline]
    fn transfer(self, to: Self, previous: [f64; 2], next: [f64; 2], lanes: &mut [TransposedState]) {
        let Self { axis: a, normal: s } = self;
        let Self { axis: b, normal: t } = to;
        // At DC and Nyquist one coordinate disappears.
        if !(a.abs() < 1.0 && b.abs() < 1.0) {
            lanes.fill(TransposedState::default());
            return;
        }
        let scale = t / s;
        // The overlap of the half angles approaches one on smooth
        // sweeps and vanishes for opposite ends of the spectrum.
        // This keeps a repeated input from driving a different resonance
        // with all the energy stored at the previous tuning.
        // The same state rings longer as |b2| approaches one. Each
        // silent step loses (1 - b2²) * z1², so the remaining sum of
        // squared outputs is the state energy divided by 1 - b2².
        let loss = |[_, b2]: [f64; 2]| 1.0 - b2 * b2;
        let retained = (loss(next) / loss(previous)).min(1.0);
        let overlap = (0.5 * (1.0 + a * b + s * t)).min(1.0);
        let carry = (retained * overlap).sqrt();
        for z in lanes {
            z.z2 = carry * (b * z.z1 + scale * (z.z2 - a * z.z1));
            z.z1 *= carry;
        }
    }
}

/// A rapidly swept section already owns its last coefficients. Store
/// the associated coordinates in place of a second copy of the poles.
/// The destination of one move becomes the origin of the next.
#[derive(Debug, Default)]
pub(super) struct Swept {
    pub(super) state: Section,
    pub(super) coefficients: Coefficients,
    coordinates: Option<Coordinates>,
}

impl Swept {
    #[inline(always)]
    pub(super) fn retune(&mut self, coefficients: Coefficients) {
        let previous = self.coefficients.feedback;
        let next = coefficients.feedback;
        let to = Coordinates::new(next);
        if let Some(from) = self.coordinates.replace(to)
            && !same_poles(previous, next)
        {
            from.transfer(to, previous, next, &mut self.state.history);
        }
        self.coefficients = coefficients;
    }

    pub(super) fn clear_history(&mut self) {
        self.state = Section::default();
        self.coordinates = None;
    }

    #[cold]
    pub(super) fn release(&mut self, quiet: [usize; 2]) {
        if self.coordinates.is_some() {
            let radius = self.coefficients.pole_radius();
            for (z, frames) in self.state.history.iter_mut().zip(quiet) {
                if frames > 0 {
                    z.decay(radius.powi(frames as i32));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{filters::Lowpass, ramp::mono_frames};

    #[test]
    fn swept_sections_keep_the_last_poles_even_after_a_rounding_only_change() {
        let mut swept = Swept::default();
        let mut reference = super::super::MovingSection::default();
        for i in 0..1024 {
            if i % 73 == 0 {
                swept.clear_history();
                reference = Default::default();
            }
            let mut tuning = Coefficients::tune::<Lowpass>(0.1, 0.707);
            match i % 7 {
                1 => tuning.feedback[1] += f64::EPSILON,
                2 => tuning.feedback[0] -= 2.0 * f64::EPSILON,
                3 => tuning = Coefficients::tune::<Lowpass>(0.0001, 0.3),
                4 => tuning = Coefficients::tune::<Lowpass>(0.49, 1.2),
                5 => tuning.feedback = [-1.5, 0.5],
                _ => {}
            }
            swept.retune(tuning);
            reference.retune(tuning);
            let x = [f64::from(i).sin(), -0.0];
            let actual = swept.state.filter(x, swept.coefficients);
            let expected = reference.state.filter(x, tuning);
            assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
        }
    }

    // Solve for the energy in the two stored samples independently of
    // the change of basis. Include the next output in the remaining tail.
    fn energy(c: Coefficients, z: TransposedState) -> f64 {
        let [b1, b2] = c.feedback;
        let a = b1 / (1. + b2);
        (z.z1 * z.z1 + z.z2 * z.z2 - 2. * a * z.z1 * z.z2) / (1. - a * a)
    }

    #[test]
    fn retuning_cannot_increase_stored_energy_or_the_sum_of_squared_tail_samples() {
        let initial = [
            TransposedState { z1: -0.2, z2: 0.7 },
            TransposedState { z1: 1., z2: 0.25 },
        ];
        let tuning = |f, q| Coefficients::tune::<Lowpass>(f, q);
        for f in [0.0001, 0.1, 0.49] {
            for q in [0.01, 1., 30.] {
                let from = tuning(f, q);
                for end in [tuning(0.001, 20.), tuning(0.25, 0.3), tuning(0.48, 1.)] {
                    for (_, frame) in mono_frames(&mut [0.; 7]) {
                        let next = from.interpolate(end, frame);
                        let mut lanes = initial;
                        let mut poles = Feedback::default();
                        poles.retune(from, &mut lanes);
                        assert_eq!(lanes, initial);
                        poles.retune(next, &mut lanes);
                        for (state, old) in lanes.into_iter().zip(initial) {
                            let before = energy(from, old);
                            let after = energy(next, state);
                            assert!(after > 0. && after <= before * (1. + 1e-8));
                            let loss = |c: Coefficients| 1. - c.feedback[1].powi(2);
                            assert!(after / loss(next) <= before / loss(from) * (1. + 1e-8));
                            let mut tail = state;
                            let sample = tail.filter(0., next);
                            let consumed = after - energy(next, tail);
                            assert!(
                                (consumed - loss(next) * sample * sample).abs() <= after * 1e-8
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn only_moving_poles_touch_the_history() {
        let mut poles = Feedback::default();
        let mut lanes = [TransposedState { z1: -0.5, z2: 0.25 }];
        let initial = lanes;
        let mut c = Coefficients::tune::<Lowpass>(0.1, 1.);
        poles.retune(c, &mut lanes);
        c.feedforward = [-1., 0., 1.];
        c.feedback[1] += f64::EPSILON;
        poles.retune(c, &mut lanes);
        assert_eq!(lanes, initial);

        c.feedback = [-1.5, 0.5];
        poles.retune(c, &mut lanes);
        assert_eq!(lanes, [TransposedState::default()]);
        lanes = initial;
        poles.retune(Coefficients::default(), &mut lanes);
        assert_eq!(lanes, [TransposedState::default()]);
    }
}
