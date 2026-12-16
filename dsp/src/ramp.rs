//! Parameter ramps over a host block or a specified number of samples.
//! The first sample takes one step and the last reaches the target.

#[derive(Debug, Clone, Copy)]
pub struct Ramp {
    remaining: f64,
}

impl Ramp {
    #[inline]
    pub fn between(self, previous: f64, target: f64) -> f64 {
        // Keep this form to preserve rounding in automated filter coefficients.
        previous * self.remaining + target * (1.0 - self.remaining)
    }
}

#[inline]
pub fn frames<'a>(
    left: &'a mut [f64],
    right: &'a mut [f64],
) -> impl Iterator<Item = (&'a mut f64, &'a mut f64, Ramp)> {
    mono_frames(left)
        .zip(right)
        .map(|((l, ramp), r)| (l, r, ramp))
}

/// Interpolate over one channel, taking the first step on its first sample.
#[inline]
pub fn mono_frames(samples: &mut [f64]) -> impl Iterator<Item = (&mut f64, Ramp)> {
    let len = samples.len();
    samples
        .iter_mut()
        .zip((0..len).rev().map(move |index| Ramp {
            remaining: index as f64 / len as f64,
        }))
}

/// The most recent block targets. The first call supplies both endpoints
/// so loading a preset cannot turn into a fade from the factory values.
#[derive(Debug, Default)]
pub struct Targets<const N: usize>(Option<[f64; N]>);

impl<const N: usize> Targets<N> {
    pub fn update(&mut self, target: [f64; N]) -> Block<N> {
        let start = self.0.replace(target).unwrap_or(target);
        Block { start, target }
    }
}

/// An immutable set of endpoints for the current render.
#[derive(Debug)]
#[must_use]
pub struct Block<const N: usize> {
    start: [f64; N],
    target: [f64; N],
}

impl<const N: usize> Block<N> {
    #[inline]
    pub fn at(&self, frame: Ramp) -> [f64; N] {
        std::array::from_fn(|i| frame.between(self.start[i], self.target[i]))
    }
}

/// Ramps span block boundaries. Repeated values must not restart them.
#[derive(Debug, Default)]
pub struct Smoother {
    current: f64,
    target: f64,
    step: f64,
    remaining: usize,
}

impl Smoother {
    pub fn set(&mut self, target: f64, frames: usize) {
        if frames == 0 {
            self.current = target;
            self.target = target;
            self.remaining = 0;
        } else if target != self.target {
            self.target = target;
            self.step = (target - self.current) / frames as f64;
            self.remaining = frames;
        }
    }

    pub fn advance(&mut self) -> f64 {
        if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 {
                self.current = self.target;
            } else {
                self.current += self.step;
            }
        }
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::{Smoother, Targets, frames, mono_frames};

    #[test]
    fn the_loaded_values_are_immediate_and_later_moves_ramp_from_zero() {
        let mut controls = Targets::default();
        let mut render = |values| {
            let block = controls.update(values);
            let mut output = [[0.; 2]; 2];
            for (slot, (_, frame)) in output.iter_mut().zip(mono_frames(&mut [0.; 2])) {
                *slot = block.at(frame);
            }
            output
        };
        assert_eq!(render([1., 0.]), [[1., 0.]; 2]);
        assert_eq!(render([0., 0.5]), [[0.5, 0.25], [0., 0.5]]);
        assert_eq!(render([0.5, 1.]), [[0.25, 0.75], [0.5, 1.]]);
    }

    #[test]
    fn fixed_duration_fades_continue_across_blocks_and_reverse_from_the_current_value() {
        let mut gain = Smoother::default();
        gain.set(1.0, 0);
        assert_eq!(gain.advance(), 1.0);
        gain.set(0.0, 4);
        assert_eq!(gain.advance(), 0.75);
        gain.set(0.0, 4);
        assert_eq!(gain.advance(), 0.5);
        gain.set(1.0, 2);
        assert_eq!(gain.advance(), 0.75);
        assert_eq!(gain.advance(), 1.0);
    }

    #[test]
    fn ramps_reach_the_target_on_the_last_frame() {
        let mut left = [0.0; 4];
        let mut right = [0.0; 4];
        for (l, r, ramp) in frames(&mut left, &mut right) {
            *l = ramp.between(0.0, 1.0);
            *r = ramp.between(2.0, -2.0);
        }
        assert_eq!(left, [0.25, 0.5, 0.75, 1.0]);
        assert_eq!(right, [1.0, 0.0, -1.0, -2.0]);
        assert_eq!(frames(&mut [], &mut []).count(), 0);
        for (_, _, ramp) in frames(&mut [0.0], &mut [0.0]) {
            assert_eq!(ramp.between(3.0, -2.0), -2.0);
        }
    }
}
