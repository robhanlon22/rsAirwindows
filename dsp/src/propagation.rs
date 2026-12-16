//! Shared nonlinear delay and distance stages.

/// A sample written in drive units. Convert from the original gain only
/// when a read head crosses a change in level.
#[derive(Clone, Copy, Debug)]
pub struct ScaledFrame<const CHANNELS: usize> {
    pub frame: [f64; CHANNELS],
    scale: f64,
}

impl<const CHANNELS: usize> Default for ScaledFrame<CHANNELS> {
    fn default() -> Self {
        Self {
            frame: [0.0; CHANNELS],
            scale: 1.0,
        }
    }
}

impl<const CHANNELS: usize> ScaledFrame<CHANNELS> {
    /// Record audio that already includes the given positive gain.
    #[inline]
    pub fn new(frame: [f64; CHANNELS], scale: f64) -> Self {
        debug_assert!(scale > 0.0 && scale.is_finite());
        Self { frame, scale }
    }

    /// Update a filter history in place when the gain changes.
    pub fn rescale(&mut self, scale: f64) {
        if self.scale != scale {
            *self = Self::new(std::array::from_fn(|i| self.read(i, scale)), scale);
        }
    }

    #[inline]
    pub fn read(self, channel: usize, scale: f64) -> f64 {
        let sample = self.frame[channel];
        if self.scale == scale {
            sample
        } else {
            (sample / self.scale) * scale
        }
    }
}

#[derive(Debug)]
pub struct Discontinuity<const LENGTH: usize = 90> {
    history: [ScaledFrame<1>; LENGTH],
    write: usize,
    position: f64,
}

impl<const LENGTH: usize> Default for Discontinuity<LENGTH> {
    fn default() -> Self {
        const { assert!(LENGTH >= 2) };
        Self {
            history: [ScaledFrame::default(); LENGTH],
            write: 1,
            position: 0.0,
        }
    }
}

impl Discontinuity {
    pub fn gain(control: impl Into<f64>, sample_rate: f64) -> f64 {
        let reference = control.into() * 70.0 + 70.0;
        7.5e-08 * 10.0f64.powf(reference / 20.0) * crate::math::scale(sample_rate)
    }
}

impl<const LENGTH: usize> Discontinuity<LENGTH> {
    /// Reset in place, including when a console reopens its tape stage.
    pub fn reset(&mut self) {
        self.history.fill(ScaledFrame::default());
        self.write = 1;
        self.position = 0.;
    }

    /// The short console and room taps use the same drive limit.
    #[inline]
    pub fn limited(&mut self, input: f64, gain: f64) -> f64 {
        self.process_scaled((input * gain).clamp(-0.222, 0.222), gain) / gain
    }

    /// Stop at one revolution. Discontapeity drives this tap directly,
    /// whereas the shorter console and room delays limit their input first.
    /// Input and output use the same positive gain.
    #[inline]
    pub fn process_scaled(&mut self, input: f64, gain: f64) -> f64 {
        self.history[self.write] = ScaledFrame::new([input], gain);
        self.position = (self.position * 0.5 + (input * (input * 0.25 - 0.5) * 0.5).abs()).min(1.0);
        let offset = self.position * LENGTH as f64;
        let fraction = offset - offset.floor();
        let first = (self.write + LENGTH - offset as usize) % LENGTH;
        let second = (first + LENGTH - 1) % LENGTH;
        self.write = (self.write + 1) % LENGTH;
        self.history[first].read(0, gain) * (1.0 - fraction)
            + self.history[second].read(0, gain) * fraction
    }
}

#[derive(Default, Debug)]
pub struct FastDistance {
    position: [f32; 4],
    velocity: [f32; 4],
}

impl FastDistance {
    pub fn process(&mut self, input: f64, distance: f32, precision: crate::Precision) -> f64 {
        // At maximum distance even the velocity stops changing. Release
        // both coordinates so reopening cannot replay the previous note.
        if distance < crate::math::NEAR_DC as f32 {
            for state in self.position.iter_mut().chain(&mut self.velocity) {
                *state =
                    crate::math::release_near_dc(f64::from(*state), f64::from(distance)) as f32;
            }
        }
        let rate = distance * 0.875;
        let first = self.position[0];
        let old = self.velocity[0];
        self.velocity[0] = if precision.is_single() {
            rate * (input as f32 * 0.5 - first - old) + old
        } else {
            (f64::from(rate) * (input * 0.5 - f64::from(first) - f64::from(old)) + f64::from(old))
                as f32
        };
        for (pair, v) in self.position.windows(2).zip(&mut self.velocity[1..]) {
            *v += distance * (pair[0] - pair[1] - *v);
        }
        self.position[0] += rate * self.velocity[0];
        for (p, v) in self.position[1..].iter_mut().zip(&self.velocity[1..]) {
            *p += distance * v;
        }
        f64::from(self.position[2] + self.position[3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_taps_recover_the_written_level_before_interpolation() {
        let mut delay = Discontinuity::<8>::default();
        // Pick a position that reads half of each previous tap after
        // the next input of zero halves it.
        delay.history[7] = ScaledFrame::new([0.25], 0.5);
        delay.history[6] = ScaledFrame::new([-0.25], 1.);
        for gain in [0.00001, 1., 3.] {
            delay.position = 3.0 / 8.;
            delay.write = 0;
            let actual = delay.process_scaled(0., gain) / gain;
            assert!((actual - 0.125).abs() < 1e-15);
        }
    }

    #[test]
    fn driven_delay_stops_at_one_turn() {
        let mut delay = Discontinuity::<256>::default();
        for x in [1000.0, -500.0, 20.0] {
            assert_eq!(delay.process_scaled(x, 1.), x);
        }
        assert_eq!(delay.position, 1.0);
    }
}
