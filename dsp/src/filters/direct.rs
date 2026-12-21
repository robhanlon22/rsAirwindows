//! Direct form I keeps two inputs and two outputs on each channel.
//! Preserve all four for nonlinear feedback and reconstruct the two
//! residuals only when moving the filter to a different tuning.
use super::Coefficients;
use crate::{biquad::TransposedState, noise};

/// Bypassed direct-form stages normally hold their histories. With
/// sparse depth automation, processing one frame in 1,024 can keep
/// the filter ringing for minutes. After the ordinary ring-out period,
/// let each skipped frame consume one frame of decay on the quiet lane.
#[derive(Debug, Default)]
pub(super) struct Silence([crate::stages::SilentFrames; 2]);

impl Silence {
    #[inline]
    pub(super) fn advance(
        &mut self,
        input: [f64; 2],
        idle: &mut [Direct],
        radius: impl Fn(usize) -> f64,
    ) -> [usize; 2] {
        let elapsed = std::array::from_fn(|ch| self.0[ch].advance(input[ch]));
        if elapsed != [0, 0] {
            for (i, stage) in idle.iter_mut().enumerate() {
                stage.decay(elapsed, radius(i));
            }
        }
        elapsed
    }
}

#[derive(Debug, Default, Clone)]
pub struct Direct {
    inputs: [[f64; 2]; 2],
    outputs: [[f64; 2]; 2],
}

impl Direct {
    /// The limiter sees the two outputs on successive frames. Keep the
    /// matching input samples in proportion when lowering either peak.
    pub(super) fn limit_history(&mut self, limit: f64) {
        if limit == 0.0 {
            *self = Self::default();
            return;
        }
        for ch in 0..2 {
            let peak = self.outputs[0][ch].abs().max(self.outputs[1][ch].abs());
            if peak > limit {
                self.attenuate(ch, limit / peak);
            }
        }
    }

    fn decay(&mut self, elapsed: [usize; 2], radius: f64) {
        for pair in self.inputs.iter_mut().chain(&mut self.outputs) {
            for (sample, frames) in pair.iter_mut().zip(elapsed) {
                if frames > 0 {
                    *sample = noise::flush_tiny(*sample * radius);
                }
            }
        }
    }

    /// Return the same gains for a differentiator that follows this
    /// section and stores its previous output separately.
    pub(crate) fn release(&mut self, coefficients: Coefficients, quiet: [usize; 2]) -> [f64; 2] {
        let radius = coefficients.pole_radius();
        std::array::from_fn(|ch| {
            if quiet[ch] == 0 {
                return 1.0;
            }
            let gain = radius.powi(quiet[ch] as i32);
            self.attenuate(ch, gain);
            gain
        })
    }

    fn attenuate(&mut self, ch: usize, gain: f64) {
        for pair in self.inputs.iter_mut().chain(&mut self.outputs) {
            pair[ch] = noise::flush_tiny(pair[ch] * gain);
        }
    }

    /// Transfer the two residuals once when a block changes the poles.
    pub(crate) fn retune(&mut self, previous: Coefficients, next: Coefficients, gain: f64) {
        if gain == 1.0 && previous.feedback == next.feedback {
            return;
        }
        self.remap(previous, next, |channels| {
            super::Feedback::transfer(previous.feedback, next.feedback, channels);
            for z in channels {
                z.z1 *= gain;
                z.z2 *= gain;
            }
        });
    }

    /// Retune the two residual samples of a direct-form biquad. On the
    /// next two calls the only contribution from an old input/output
    /// pair is a2*x - b2*y. Reconstruct the shortest pair giving that
    /// residual so we never divide by a single tap that can vanish.
    #[inline]
    pub(super) fn remap(
        &mut self,
        previous: Coefficients,
        next: Coefficients,
        change: impl FnOnce(&mut [TransposedState; 2]),
    ) {
        let [_, old_a1, old_a2] = previous.feedforward;
        let [old_b1, old_b2] = previous.feedback;
        let [_, a1, a2] = next.feedforward;
        let [b1, b2] = next.feedback;
        let length = a2 * a2 + b2 * b2;
        debug_assert!(length > 0.0);
        let inverse = length.recip();
        let mut residuals = std::array::from_fn(|ch| {
            let x = self.inputs[0][ch];
            let y = self.outputs[0][ch];
            TransposedState {
                z1: old_a1 * x + old_a2 * self.inputs[1][ch]
                    - old_b1 * y
                    - old_b2 * self.outputs[1][ch],
                z2: old_a2 * x - old_b2 * y,
            }
        });
        change(&mut residuals);
        for (ch, residual) in residuals.into_iter().enumerate() {
            let recent = residual.z2 * inverse;
            self.inputs[0][ch] = recent * a2;
            self.outputs[0][ch] = -recent * b2;
            let older =
                (residual.z1 - a1 * self.inputs[0][ch] + b1 * self.outputs[0][ch]) * inverse;
            self.inputs[1][ch] = older * a2;
            self.outputs[1][ch] = -older * b2;
        }
    }

    /// With g = tan(π f), the unforced biquad cannot increase
    /// (y1 + y2)² + ((y1 - y2) / g)². A falling cutoff would increase
    /// the second term before that step. Scale only the difference to
    /// preserve this energy, leaving the input history and sum alone.
    #[inline]
    pub fn follow_cutoff(&mut self, previous_g: f64, g: f64) {
        if g < previous_g {
            let scale = 0.5 * (1.0 - g / previous_g);
            let [recent, older] = &mut self.outputs;
            for (a, b) in recent.iter_mut().zip(older) {
                let delta = (*a - *b) * scale;
                *a -= delta;
                *b += delta;
            }
        }
    }

    /// Carry the pending response across a change of filter shape.
    /// Even when the poles match, applying the new numerator to old
    /// input history can give a high-Q filter a large impulse.
    /// Both responses must have the same poles. The new section must
    /// have a nonzero second-order input or feedback coefficient.
    pub fn change_response(&mut self, previous: Coefficients, next: Coefficients) {
        debug_assert_eq!(previous.feedback, next.feedback);
        self.remap(previous, next, |_| {});
    }

    /// A jump in cutoff can feed the two previous outputs back in phase.
    /// Reduce that pair together, leaving the actual input history intact.
    #[inline]
    pub fn bound<const LIMIT: u16>(&mut self) {
        let [recent, older] = &mut self.outputs;
        for (a, b) in recent.iter_mut().zip(older) {
            crate::biquad::bound_pair::<LIMIT>(a, b);
        }
    }

    #[inline]
    pub fn filter(&mut self, input: [f64; 2], coefficients: Coefficients) -> [f64; 2] {
        self.shaped(input, coefficients, |x| (x, x))
    }

    /// In the original Z filters the clipped output also becomes the next feedback sample.
    #[inline]
    pub(super) fn filter_clipped(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
    ) -> [f64; 2] {
        self.shaped(input, coefficients, |x| {
            let clipped = x.clamp(-1.0, 1.0);
            (clipped, clipped)
        })
    }

    /// A nonlinear section can send different levels to its feedback path
    /// and to the next section. Return (feedback, audible output) in that order.
    #[inline]
    pub(crate) fn shaped(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
        shape: impl Fn(f64) -> (f64, f64),
    ) -> [f64; 2] {
        self.shaped_by_channel(input, coefficients, |_, sample| shape(sample))
    }

    pub(super) fn shaped_by_channel(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
        shape: impl Fn(usize, f64) -> (f64, f64),
    ) -> [f64; 2] {
        let [a0, a1, a2] = coefficients.feedforward;
        let [b1, b2] = coefficients.feedback;
        let output = std::array::from_fn(|ch| {
            let sample = a0 * input[ch] + a1 * self.inputs[0][ch] + a2 * self.inputs[1][ch]
                - b1 * self.outputs[0][ch]
                - b2 * self.outputs[1][ch];
            shape(ch, sample)
        });
        self.inputs = [input, self.inputs[0]];
        self.outputs = [output.map(|pair| pair.0), self.outputs[0]];
        output.map(|pair| pair.1)
    }
}

#[cfg(test)]
mod tests {
    use super::{Coefficients, Direct, TransposedState};

    #[test]
    fn suspended_filters_decay_at_the_larger_pole_radius() {
        let radius = |feedback| {
            Coefficients {
                feedforward: [0.; 3],
                feedback,
            }
            .pole_radius()
        };
        assert_eq!(radius([-0.25, -0.125]), 0.5);
        assert_eq!(radius([1., 0.1875]), 0.75);
        assert_eq!(radius([0., 0.25]), 0.5);
        assert_eq!(radius([-1., 0.25]), 0.5);
    }

    #[test]
    fn lower_ceiling_limits_both_outputs_and_the_corresponding_inputs_on_one_lane() {
        let mut stage = Direct {
            inputs: [[1., 0.25], [-0.5, 0.125]],
            outputs: [[0.5, 0.125], [-1., 0.25]],
        };
        stage.limit_history(0.25);
        assert_eq!(stage.inputs, [[0.25, 0.25], [-0.125, 0.125]]);
        assert_eq!(stage.outputs, [[0.125, 0.125], [-0.25, 0.25]]);
        stage.limit_history(0.);
        assert_eq!(stage.inputs, [[0.; 2]; 2]);
        assert_eq!(stage.outputs, [[0.; 2]; 2]);
    }

    #[test]
    fn sparse_depth_ages_only_the_silent_channel_after_the_hold() {
        let mut idle = [Direct {
            inputs: [[1.; 2]; 2],
            outputs: [[-1.; 2]; 2],
        }];
        let mut silence = super::Silence::default();
        for _ in 0..crate::stages::HISTORY_FRAMES {
            assert_eq!(silence.advance([0., 0.5], &mut idle, |_| 0.5), [0, 0]);
        }
        assert_eq!(idle[0].inputs, [[1.; 2]; 2]);
        assert_eq!(silence.advance([0., 0.], &mut idle, |_| 0.5), [1, 0]);
        assert_eq!(idle[0].inputs, [[0.5, 1.]; 2]);
        assert_eq!(idle[0].outputs, [[-0.5, -1.]; 2]);
        assert_eq!(silence.advance([1., 0.], &mut idle, |_| 0.5), [0, 0]);
        assert_eq!(idle[0].inputs, [[0.5, 1.]; 2]);
    }

    #[test]
    fn remapping_preserves_the_residual_if_either_last_tap_is_zero() {
        let previous = Coefficients {
            feedforward: [0.25, 0.5, 0.25],
            feedback: [-0.5, 0.25],
        };
        for (a2, b2) in [(0., 0.5), (-0.25, 0.), (0.5, -0.25)] {
            let mut direct = Direct::default();
            let mut expected = [TransposedState::default(); 2];
            for pair in [[0.5, -0.25], [0.125, 0.375]] {
                direct.filter(pair, previous);
                for (state, x) in expected.iter_mut().zip(pair) {
                    state.filter(x, previous);
                }
            }
            let next = Coefficients {
                feedforward: [0.5, -0.25, a2],
                feedback: [0.25, b2],
            };
            direct.remap(previous, next, |channels| {
                for z in channels {
                    z.z2 *= 0.5;
                }
            });
            for z in &mut expected {
                z.z2 *= 0.5;
            }
            for input in [[0.125, -0.25], [0., 0.], [0., 0.]] {
                for ((state, x), y) in expected
                    .iter_mut()
                    .zip(input)
                    .zip(direct.filter(input, next))
                {
                    assert!((state.filter(x, next) - y).abs() < 1e-14);
                }
            }
        }
    }

    #[test]
    fn bounding_outputs_preserves_their_ratio_and_leaves_the_inputs_alone() {
        let inputs = [[1024.0, -320.0], [51.0, -33.0]];
        let mut history = Direct {
            inputs,
            outputs: [[128.0, 2.0], [-32.0, -1.0]],
        };
        history.bound::<64>();
        assert_eq!(history.outputs, [[64.0, 2.0], [-16.0, -1.0]]);
        assert_eq!(history.inputs, inputs);
    }
}
