use super::Dynamics;
use crate::{
    math,
    stages::{Hold, SilentFrames},
};

#[derive(Debug, Default)]
pub struct Curve(Follower<1>);

#[derive(Debug)]
pub struct Follower<const MAX_GAIN: u8> {
    gain: f64,
    recovery: Option<SilentFrames>,
}

impl<const MAX_GAIN: u8> Default for Follower<MAX_GAIN> {
    fn default() -> Self {
        const { assert!(MAX_GAIN > 0) };
        Self {
            gain: f64::from(MAX_GAIN),
            recovery: None,
        }
    }
}

/// Signed gain update for a single sample after gain staging. At a
/// magnitude above 0.25 the angle jumps to four radians, reducing gain.
pub fn gain_delta(x: f64) -> f64 {
    let magnitude = (x * 4.0).abs();
    let angle = if magnitude > 1.0 { 4.0 } else { magnitude };
    angle.sin() * x.powf(4.0)
}

impl<const MAX_GAIN: u8> Follower<MAX_GAIN> {
    pub fn apply<const N: usize>(&mut self, dry: [f64; N]) -> [f64; N] {
        self.apply_at(dry, Hold::ORIGINAL)
    }

    pub fn apply_at<const N: usize>(&mut self, dry: [f64; N], hold: Hold) -> [f64; N] {
        self.process_at(dry.map(|x| x * 0.5), hold).map(|x| x * 2.)
    }

    /// Follow the linked signal at the detector's own level.
    #[inline]
    pub(crate) fn process<const N: usize>(&mut self, input: [f64; N]) -> [f64; N] {
        self.process_at(input, Hold::ORIGINAL)
    }

    fn process_at<const N: usize>(&mut self, input: [f64; N], hold: Hold) -> [f64; N] {
        let frame = self.apply_gain(input, hold.step());
        if let Some(wait) = &mut self.recovery
            && wait.advance_at(true, hold) > 0
        {
            let maximum = f64::from(MAX_GAIN);
            self.gain = hold.release_to_unity(self.gain / maximum) * maximum;
        }
        frame
    }

    #[inline]
    fn apply_gain<const N: usize>(&mut self, input: [f64; N], step: f64) -> [f64; N] {
        let maximum = f64::from(MAX_GAIN);
        let gain = self.gain.clamp(1.0 / 128.0, maximum);
        let frame = input.map(|x| x * gain);
        let next = frame.into_iter().fold(gain, |g, x| g + gain_delta(x));
        // Ordinary increments represent one design interval. A single
        // overload that would hit the floor still limits immediately.
        self.gain = if step == 1. || next <= 1. / 128. {
            next
        } else {
            gain + (next - gain) * step
        };
        // The fifth-power update can round away near the gain floor.
        // Keep the ordinary hold until then. Only actual compression
        // can cancel recovery, even if full gain would compress this sample.
        if self.gain <= 1.0 / 32.0 || self.recovery.is_some() {
            if self.gain >= maximum || math::peak(frame) > 0.25 {
                self.recovery = None;
            } else {
                self.recovery.get_or_insert_default();
            }
        }
        frame
    }
}

impl Follower<1> {
    /// Follow one return independently. Recover quickly only after the
    /// unattenuated tail has stayed below a 16-bit step. New material
    /// can keep a room ringing indefinitely, so allow a slow release
    /// while input is present. A silent input leaves the tail alone.
    #[inline]
    pub fn room_return(&mut self, sample: f64, trim: f64, dry: [f64; 2]) -> f64 {
        const QUIET: f64 = 1.0 / 32768.0;
        let [wet] = self.apply_gain([sample * trim], 1.);
        if let Some(wait) = &mut self.recovery {
            if wait.advance_while(sample.abs() <= QUIET) > 0 {
                self.gain = math::release_to_unity(self.gain);
            } else if math::peak(dry) > QUIET {
                self.gain += self.gain / 65536.;
            }
        }
        wet / trim
    }
}

impl Dynamics<0> for Curve {
    type Settings = Hold;
    fn prepare<const N: usize>(&mut self, rate: f64, _: &[f32; 0]) -> Self::Settings {
        Self::Settings::new(rate, 44100.)
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], hold: &Self::Settings) -> [f64; N] {
        self.0.apply_at(dry, *hold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stages::HISTORY_FRAMES;

    #[test]
    fn gain_recovers_from_the_floor_under_constant_low_input() {
        for peak in [1.071, 1.1] {
            let mut stage = Follower::<2>::default();
            stage.apply([peak; 2]);
            let first = stage.apply([0.03125; 2])[0];
            assert!(first < 0.0003);
            for _ in 1..HISTORY_FRAMES {
                assert_eq!(stage.apply([0.03125; 2])[0], first);
            }
            for _ in 0..8192 {
                stage.apply([0.03125; 2]);
            }
            assert_eq!(stage.apply([0.03125; 2]), [0.0625; 2]);
        }
    }

    #[test]
    fn ordinary_compression_keeps_its_hold_and_either_channel_can_delay_recovery() {
        let mut ordinary = Follower::<1>::default();
        ordinary.apply([1.; 2]);
        let held = ordinary.gain;
        assert!((0.8..1.).contains(&held));
        for _ in 0..16384 {
            ordinary.apply([0.; 2]);
        }
        assert_eq!(ordinary.gain, held);

        let mut stage = Follower::<1>::default();
        stage.apply([2.; 2]);
        for ch in [1, 0, 1] {
            for _ in 1..HISTORY_FRAMES {
                stage.apply([0.; 2]);
            }
            let mut overload = [0.; 2];
            overload[ch] = 128.;
            assert_eq!(stage.apply(overload)[ch], 1.);
        }
        for _ in 0..8192 {
            stage.apply([0.; 2]);
        }
        assert_eq!(stage.gain, 1.);
    }

    #[test]
    fn the_input_can_resume_before_gain_has_recovered() {
        let mut stage = Follower::<2>::default();
        stage.apply([1.1; 2]);
        for i in 0..16384 {
            let sample = if i % 1024 == 0 { 0.3 } else { 0.03125 };
            let [l, r] = stage.apply([sample, -sample]);
            assert_eq!(l, -r);
            if i == 15360 {
                assert!((0.45..=0.61).contains(&l), "{l}");
            }
        }
    }

    #[test]
    fn a_room_return_waits_for_the_end_of_the_tail() {
        let mut stage = Follower::<1>::default();
        stage.room_return(4., 0.5, [4.; 2]);
        for _ in 0..16384 {
            let x = stage.room_return(0.01, 0.5, [0.; 2]);
            assert!(x < 0.0001);
        }
        // A late reflection can pause an ongoing release. It must not
        // leave the channel stuck at an intermediate gain.
        for _ in 0..HISTORY_FRAMES + 128 {
            stage.room_return(0., 0.5, [0.; 2]);
        }
        let level = stage.gain;
        assert!((0.5..0.75).contains(&level));
        stage.room_return(0.001, 0.5, [0.; 2]);
        for _ in 0..HISTORY_FRAMES {
            stage.room_return(0., 0.5, [0.; 2]);
        }
        assert!((level - stage.gain).abs() < 1e-12);
        for _ in 0..8192 {
            stage.room_return(0., 0.5, [0.; 2]);
        }
        assert_eq!(stage.gain, 1.);
    }

    #[test]
    fn continuous_input_can_keep_the_reverb_above_the_release_threshold() {
        let mut stage = Follower::<1>::default();
        stage.room_return(8., 0.25, [8.; 2]);
        let mut last = 0.;
        for _ in 0..350_000 {
            let wet = stage.room_return(0.03125, 0.25, [0., 0.0625]);
            if last > 0. {
                assert!(wet >= last && wet - last < 1e-6);
            }
            last = wet;
        }
        assert_eq!(last, 0.03125);
    }
}
