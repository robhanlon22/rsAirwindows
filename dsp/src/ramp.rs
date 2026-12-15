//! Parameter ramps over a host block or a specified number of samples.
//! The first sample takes one step and the last reaches the target.

#[derive(Debug, Clone, Copy)]
pub(crate) struct Ramp {
    remaining: f64,
}

impl Ramp {
    #[inline]
    pub(crate) fn between(self, previous: f64, target: f64) -> f64 {
        // Keep this form to preserve rounding in automated filter coefficients.
        previous * self.remaining + target * (1.0 - self.remaining)
    }
}

#[inline]
pub(crate) fn frames<'a>(
    left: &'a mut [f64],
    right: &'a mut [f64],
) -> impl Iterator<Item = (&'a mut f64, &'a mut f64, Ramp)> {
    let len = left.len();
    (0..len)
        .rev()
        .zip(left.iter_mut().zip(right))
        .map(move |(index, (l, r))| {
            let remaining = index as f64 / len as f64;
            (l, r, Ramp { remaining })
        })
}

/// Ramps span block boundaries. Repeated values must not restart them.
#[derive(Default)]
pub(crate) struct Smoother {
    current: f64,
    target: f64,
    step: f64,
    remaining: usize,
}

impl Smoother {
    pub(crate) fn set(&mut self, target: f64, frames: usize) {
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

    pub(crate) fn next(&mut self) -> f64 {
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
    use super::{frames, Smoother};

    #[test]
    fn fixed_duration_fades_continue_across_blocks_and_reverse_from_the_current_value() {
        let mut gain = Smoother::default();
        gain.set(1.0, 0);
        assert_eq!(gain.next(), 1.0);
        gain.set(0.0, 4);
        assert_eq!(gain.next(), 0.75);
        gain.set(0.0, 4);
        assert_eq!(gain.next(), 0.5);
        gain.set(1.0, 2);
        assert_eq!(gain.next(), 0.75);
        assert_eq!(gain.next(), 1.0);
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
