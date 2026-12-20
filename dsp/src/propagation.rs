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

/// Drive is a level, independent of the recording clock. The head
/// position has a half-life of one 44.1 kHz sample.
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub gain: f64,
    scale: f64,
    retain: f64,
}

impl Drive {
    #[inline]
    pub fn new(gain: f64, scale: f64) -> Self {
        Self {
            gain,
            scale,
            retain: 0.5_f64.powf(1. / scale),
        }
    }

    pub fn top(control: impl Into<f64>, rate: f64) -> Self {
        let reference = control.into() * 70.0 + 70.0;
        Self::new(
            7.5e-08 * 10.0f64.powf(reference / 20.0),
            crate::math::scale(rate),
        )
    }

    #[inline]
    #[must_use]
    pub fn follow(mut self, control: &mut crate::ramp::Control) -> Self {
        self.gain = control.at_rate(self.gain, self.scale * 44100.);
        self
    }
}

/// Keep ultrasound out of the level detector. Above 44.1 kHz it
/// would otherwise modulate the read head at an audible difference tone.
#[derive(Debug, Default)]
pub struct Band {
    scale: f64,
    ultrasonic: crate::biquad::Stereo,
}

impl Band {
    #[inline]
    pub fn process(&mut self, frame: [f64; 2], drive: Drive) -> [f64; 2] {
        if self.scale != drive.scale {
            self.scale = drive.scale;
            if self.scale > 1. {
                self.ultrasonic.retune::<crate::filters::Lowpass>(
                    (0.5 / self.scale).min(0.499),
                    std::f64::consts::FRAC_1_SQRT_2,
                );
            } else {
                self.ultrasonic = Default::default();
            }
        }
        if self.scale > 1. {
            self.ultrasonic.frame(frame)
        } else {
            frame
        }
    }
}

#[derive(Debug)]
pub struct Discontinuity<const LENGTH: usize = 90, const BANKS: usize = 5> {
    // The host can run up to 4.36 times faster than the design clock.
    // Reverbs with their own design clock need only one bank.
    history: [[f64; LENGTH]; BANKS],
    write: usize,
    position: f64,
}

impl<const LENGTH: usize, const BANKS: usize> Default for Discontinuity<LENGTH, BANKS> {
    fn default() -> Self {
        const { assert!(LENGTH >= 2 && BANKS >= 1) };
        Self {
            history: [[0.; LENGTH]; BANKS],
            write: 0,
            position: 0.,
        }
    }
}

impl<const LENGTH: usize, const BANKS: usize> Discontinuity<LENGTH, BANKS> {
    pub fn reset(&mut self) {
        self.history.as_flattened_mut().fill(0.);
        self.write = 0;
        self.position = 0.;
    }

    /// The short console and room taps use the same drive limit.
    #[inline]
    pub fn limited(&mut self, input: f64, drive: Drive) -> f64 {
        self.limited_at::<LENGTH>(input, drive)
    }

    #[inline(always)]
    fn limited_at<const DESIGN: usize>(&mut self, input: f64, drive: Drive) -> f64 {
        self.process_at::<DESIGN>((input * drive.gain).clamp(-0.222, 0.222), drive) / drive.gain
    }

    /// The oldest addressable design sample is one before the write
    /// head wraps. Pin a driven head there instead of splicing to now.
    #[inline]
    pub fn process_scaled(&mut self, input: f64, drive: Drive) -> f64 {
        self.process_at::<LENGTH>(input, drive)
    }

    #[inline(always)]
    fn process_at<const DESIGN: usize>(&mut self, input: f64, drive: Drive) -> f64 {
        let history = self.history.as_flattened_mut();
        history[self.write] = input / drive.gain;
        let force = (input * (input * 0.25 - 0.5)).abs();
        self.position = (self.position * drive.retain + force * (1. - drive.retain)).min(1.);
        let samples = (self.position * DESIGN as f64).min((DESIGN - 1) as f64);
        // The original two-point blend is part of the response. Its
        // two end points stay one design sample apart, even at 192 kHz.
        let at = |age| history[(self.write + age) % history.len()];
        let sample = |lag: usize| {
            // A single bank can run directly at its design clock.
            // Integer cubic taps have weights [0, 1, 0, 0].
            if BANKS == 1 && drive.scale == 1. {
                at(lag)
            } else if lag == 0 {
                at(0)
            } else {
                crate::delay::FractionalTap::new(lag as f64 * drive.scale).read(at)
            }
        };
        let whole = samples as usize;
        let fraction = samples - whole as f64;
        let out = if fraction == 0. {
            sample(whole)
        } else {
            sample(whole) * (1. - fraction) + sample(whole + 1) * fraction
        };
        self.write = (self.write + history.len() - 1) % history.len();
        out * drive.gain
    }
}

/// ConsoleX keeps the 90-sample displacement law at a fixed design
/// rate. Limiting the drive to ±0.222 bounds the force and its running
/// average by 0.222 * (0.5 + 0.222 / 4). The farthest read is therefore
/// floor(90 * 0.123321) + 1 = 12, including the interpolation neighbor.
#[derive(Debug, Default)]
pub(crate) struct ConsoleHead(Discontinuity<16, 1>);

impl ConsoleHead {
    #[inline(always)]
    pub(crate) fn process(&mut self, input: f64, gain: f64) -> f64 {
        self.0.limited_at::<90>(input, Drive::new(gain, 1.))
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
        // both coordinates so reopening cannot restore the old output.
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
    fn limited_console_head_retains_every_reachable_age() {
        let mut compact = ConsoleHead::default();
        let mut original = Discontinuity::<90, 1>::default();
        let mut oldest = 0;
        for i in 0..8192 {
            let gain = [0.0001, 0.4, 1.9, 7.5, 1.][i % 5];
            let sample = match i % 257 {
                0..=127 => -10000.,
                128..=155 => 10000.,
                156..=163 => -0.,
                164..=187 => 0.,
                _ => (i as f64 * 0.431).sin(),
            };
            let expected = original.limited(sample, Drive::new(gain, 1.));
            let actual = compact.process(sample, gain);
            oldest = oldest.max((original.position * 90.).ceil() as usize);
            assert_eq!(actual.to_bits(), expected.to_bits());
        }
        assert_eq!(oldest, 12);
    }

    #[test]
    fn both_taps_recover_the_written_level_before_interpolation() {
        let mut delay = Discontinuity::<8>::default();
        // Pick a position that reads half of each previous tap after
        // the next input of zero halves it.
        delay.history[0][1] = 0.25 / 0.5;
        delay.history[0][2] = -0.25;
        for gain in [0.00001, 1., 3.] {
            delay.position = 3.0 / 8.;
            delay.write = 0;
            let actual = delay.process_scaled(0., Drive::new(gain, 1.)) / gain;
            assert!((actual - 0.125).abs() < 1e-15);
        }
    }

    #[test]
    fn drive_and_head_position_are_independent_of_the_host_clock() {
        for multiplier in 1..=4 {
            let drive = Drive::top(0.9, 44100. * f64::from(multiplier));
            let mut delay = Discontinuity::<90>::default();
            assert_eq!(drive.gain, Drive::top(0.9, 44100.).gain);
            for time in 1..=8 {
                for _ in 0..multiplier {
                    delay.process_scaled(0.2, drive);
                }
                let expected = 0.09 * (1. - 0.5_f64.powi(time));
                assert!((delay.position - expected).abs() < 1e-14);
            }
        }
    }

    #[test]
    fn driven_delay_stops_at_one_turn() {
        let mut delay = Discontinuity::<256>::default();
        let drive = Drive::new(1., 4.);
        for i in 0..2048 {
            let x = f64::from(i + 100);
            let expected = if i < 255 * 4 {
                0.
            } else {
                x - f64::from(255 * 4)
            };
            assert_eq!(delay.process_scaled(x, drive), expected);
        }
        assert_eq!(delay.position, 1.0);
    }
}
