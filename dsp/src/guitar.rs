//! The guitar models split each stage into successive residual bands.
use crate::{
    filters::angle::{Bank, Pole},
    math,
    stages::{Depth, HISTORY_FRAMES, SilentFrames},
};

pub mod amp;

/// Each stage splits a stereo frame into residual bands. Adjacent poles
/// use the same tuning with independent signal history.
#[derive(Debug)]
pub struct Stack<const N: usize, const STAGES: usize = 20> {
    stages: Box<[[[Pole; 2]; N]]>,
    depth: Depth<STAGES>,
    silence: [SilentFrames; 2],
    skipped: [[usize; 2]; STAGES],
}

impl<const N: usize, const STAGES: usize> Default for Stack<N, STAGES> {
    fn default() -> Self {
        Self {
            stages: vec![[[Pole::default(); 2]; N]; STAGES].into_boxed_slice(),
            depth: Depth::default(),
            silence: Default::default(),
            skipped: [[0; 2]; STAGES],
        }
    }
}
impl<const N: usize, const STAGES: usize> Stack<N, STAGES> {
    pub fn clear(&mut self) {
        self.stages.fill([[Pole::default(); 2]; N]);
        self.depth = Depth::default();
        self.silence = Default::default();
        self.skipped.fill([0; 2]);
    }

    /// Models with variable depth call this once per block,
    /// including blocks with zero stages. Retire any associated shaper state
    /// at the same time as the band histories. Return the silent frames
    /// beyond the original tail so the speaker can use the same clock.
    pub fn prepare(
        &mut self,
        count: usize,
        left: &[f64],
        right: &[f64],
        mut retire: impl FnMut(usize),
    ) -> [usize; 2] {
        let previous = self.depth.active_count();
        self.depth.advance(count, left.len(), |stage| {
            self.stages[stage] = [[Pole::default(); 2]; N];
            self.skipped[stage] = [0; 2];
            retire(stage);
        });
        // One frame at high drive can keep reopening a stage before it
        // expires. Accumulate missed decay and apply it once on return.
        for stage in previous..count {
            self.resume(stage);
        }
        let quiet = [
            self.silence[0].count_block(left),
            self.silence[1].count_block(right),
        ];
        for (ch, elapsed) in quiet.into_iter().enumerate() {
            if elapsed > 0 {
                for stage in &mut self.skipped[count..] {
                    stage[ch] = stage[ch].saturating_add(elapsed);
                }
            }
        }
        quiet
    }

    fn resume(&mut self, stage: usize) {
        for (ch, frames) in std::mem::take(&mut self.skipped[stage])
            .into_iter()
            .enumerate()
        {
            if frames == 0 {
                continue;
            }
            // Longer gaps were already cleared by Depth::advance.
            debug_assert!(frames < HISTORY_FRAMES);
            let gain = math::release(1.0).powi(frames as i32);
            for pair in &mut self.stages[stage] {
                pair[ch].attenuate(gain);
            }
        }
    }

    #[inline]
    pub fn equalize(
        &mut self,
        stage: usize,
        frame: [f64; 2],
        gains: &[f64],
        frequency: f64,
        tuning: f64,
    ) -> [f64; 2] {
        self.shape(stage, frame, gains, frequency, tuning, |_, _, x| x)
    }

    /// Shape each partial sum before adding the next band. The final
    /// gain applies to the low-frequency remainder after all N splits.
    #[inline]
    pub fn shape(
        &mut self,
        stage: usize,
        mut frame: [f64; 2],
        gains: &[f64],
        mut frequency: f64,
        tuning: f64,
        mut shape: impl FnMut(usize, usize, f64) -> f64,
    ) -> [f64; 2] {
        let mut sum = [0.0; 2];
        for (band, (pair, &gain)) in self.stages[stage].iter_mut().zip(gains).enumerate() {
            for ch in 0..2 {
                let low = pair[ch].filter(frame[ch], frequency);
                sum[ch] = shape(ch, band, sum[ch] + (frame[ch] - low) * gain);
                frame[ch] = low;
            }
            frequency *= tuning;
        }
        std::array::from_fn(|ch| sum[ch] + frame[ch] * gains[N])
    }
}

#[derive(Debug)]
pub struct Deluxe<const N: usize> {
    pub drive: f64,
    pub pad: f64,
    pub gains: [f64; N],
}

impl Deluxe<13> {
    /// PointyDeluxe and PunchyDeluxe use the strongest band for drive.
    pub fn from_bands(params: &[f32; 10]) -> Self {
        let mut gains = [1.0; 13];
        let mut drive: f64 = 1.0;
        let mut pad: f64 = 1.0;
        for (gain, &control) in gains[1..11].iter_mut().zip(params) {
            *gain = (f64::from(control) * 2.0).sqrt();
            drive = drive.max(*gain);
            pad = pad.min(*gain);
        }
        gains[0] = ((1.0 + gains[1]) * 0.5).min(gains[1]);
        Self {
            gains,
            drive,
            pad: pad.sqrt(),
        }
    }
}

impl Deluxe<15> {
    /// Both second-generation models tilt the bands from the first updated
    /// gain. They differ in how the top control sets the starting point.
    pub fn tilted(params: &[f32; 10], top: f64) -> Self {
        let mut gains = [1.0; 15];
        let step = (f64::from(params[9]) + 0.5 - top) * 0.1;
        gains[1] = (top + step).max(0.0);
        for j in 2..15 {
            gains[j] = (gains[1] + step * j as f64).max(0.0);
        }
        let mut drive = gains[1];
        for (gain, &control) in gains[2..10].iter_mut().zip(&params[1..9]) {
            *gain *= f64::from(control) + 0.5;
            drive = drive.max(*gain);
        }
        let pad = if drive > 1.0 {
            (1.0 / drive).sqrt()
        } else {
            1.0
        };
        Self { drive, pad, gains }
    }
}
pub fn voicing(params: &[f32; 10]) -> [f64; 10] {
    let mut gains = [0.0; 10];
    for (pair, &control) in gains.chunks_exact_mut(2).zip(&params[1..6]) {
        pair[0] = (f64::from(control) * 2.0).sqrt();
    }
    for i in (1..9).step_by(2) {
        gains[i] = (gains[i - 1] + gains[i + 1]) * 0.5;
    }
    gains[9] = gains[8];
    gains
}

#[derive(Debug, Default)]
pub struct Speaker {
    low: Bank,
    high: Bank,
}

impl Speaker {
    /// Use the silent-frame count returned for this channel by [`Stack::prepare`].
    pub fn prepare(&mut self, low: f64, high: f64, frames: usize, quiet: usize) {
        self.low.prepare(low, frames, quiet);
        self.high.prepare(high, frames, quiet);
    }

    #[inline]
    pub fn process(&mut self, x: f64) -> f64 {
        let (treble, _) = self.low.split(x);
        self.high.split(treble).1
    }
}

#[derive(Debug, Default)]
pub struct Gate {
    negative: bool,
    crossing: i32,
    release: f64,
}

impl Gate {
    pub fn track(&mut self, x: f64, threshold: f64) {
        if x > 0.0 {
            if self.negative {
                self.crossing = 66;
            }
            self.negative = false;
        } else {
            self.crossing = (self.crossing + 1).min(220);
            self.negative = true;
        }
        // Before a negative half-cycle has established a hold time,
        // keep the gate open through the first crossing. Applying the
        // higher retrigger threshold here would chop quiet attacks.
        let trigger = if self.crossing <= 1 || self.release == 0.0 {
            x.abs() > threshold
        } else {
            x.abs() > threshold * 1.1 && self.release < f64::from(self.crossing)
        };
        self.release = if trigger {
            f64::from(self.crossing.max(1))
        } else {
            (self.release - 0.028331119964586).max(0.0)
        };
    }

    pub fn apply(&self, x: f64) -> f64 {
        let level = self.release.min(1.0);
        if level == 0.0 {
            0.0
        } else if level == 1.0 {
            x
        } else {
            x * level + (1.0 - x.abs().cos()).copysign(x) * (1.0 - level)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_positive_attack_stays_open_through_the_first_crossing() {
        let mut gate = Gate::default();
        let threshold = 0.5_f64.powi(3) / 3.0 + 0.00018;
        for x in std::iter::repeat_n(0.044, 80).chain([-0.044]) {
            gate.track(x, threshold);
            assert_eq!(gate.apply(x), x);
        }
        for _ in 0..40 {
            gate.track(0.0, threshold);
        }
        assert_eq!(gate.apply(0.1), 0.0);
    }

    #[test]
    fn closed_gate_lets_speaker_tails_reach_zero_without_subnormals() {
        let mut speaker = Speaker::default();
        speaker.prepare(0.0625, 0.8, 32769, 0);
        speaker.process(0.5);
        let mut sample = 0.0;
        for _ in 0..32_768 {
            sample = speaker.process(0.0);
            assert!(!sample.is_subnormal());
        }
        assert_eq!(sample, 0.0);
    }

    #[test]
    fn dormant_speaker_poles_do_not_replay_old_audio_on_silence() {
        for reduced in [0.25, 0.0] {
            let mut speaker = Speaker::default();
            speaker.prepare(0., 0.75, 256, 0);
            for _ in 0..256 {
                speaker.process(0.25);
            }
            speaker.prepare(0., reduced, 16_384, 16_384 - HISTORY_FRAMES);
            for _ in 0..16_384 {
                speaker.process(0.0);
            }
            speaker.prepare(0., 0.75, 128, 128);
            let peak = (0..128)
                .map(|_| speaker.process(0.0).abs())
                .fold(0.0_f64, f64::max);
            assert!(peak < 1e-8, "reopened at {reduced}: {peak}");
        }
    }

    #[test]
    fn stack_clear_keeps_storage_and_erases_channel_history() {
        let mut stack = Stack::<2, 3>::default();
        let address = stack.stages.as_ptr();
        let gains = [0.3, 0.7, 1.0];

        let impulse = [0.0, 1.0];
        let first = stack.equalize(2, impulse, &gains, 0.8, 0.65);
        let [left, right] = stack.equalize(2, [0.0; 2], &gains, 0.8, 0.65);
        assert_eq!(left, 0.0);
        assert_ne!(right, 0.0);
        stack.clear();
        assert_eq!(stack.stages.as_ptr(), address);
        assert_eq!(stack.equalize(2, impulse, &gains, 0.8, 0.65), first);
    }

    #[test]
    fn intermittent_drive_releases_only_the_channel_without_input() {
        let mut stack = Stack::<1, 1>::default();
        let gains = [0., 1.];
        stack.prepare(1, &[1.], &[1.], |_| {});
        stack.equalize(0, [1.; 2], &gains, 0.5, 0.5);
        let mut live_pole = stack.stages[0][0][1];
        // Keep the right input live while bypassing the sole stage.
        for _ in 0..5 {
            stack.prepare(0, &[0.; 1023], &[0.1; 1023], |_| {});
            stack.prepare(1, &[0.], &[0.1], |_| {
                panic!("brief bypass must keep history")
            });
            stack.equalize(0, [0.; 2], &gains, 0.5, 0.5);
            live_pole.filter(0., 0.5);
        }
        let [quiet, live] = stack.equalize(0, [0.; 2], &gains, 0.5, 0.5);
        let unchanged = live_pole.filter(0., 0.5);
        assert_ne!(unchanged, 0.);
        assert_eq!(live, unchanged);
        assert!(quiet.abs() < live.abs() * 1e-8);
    }

    #[test]
    fn tilted_bands_use_the_updated_first_gain() {
        let mut params = [0.5; 10];
        params[9] = 1.0;
        let voicing = Deluxe::tilted(&params, 1.0);
        assert_eq!(voicing.gains[1], 1.05);
        assert_eq!(voicing.gains[2], 1.05 + 0.05 * 2.0);
    }
}
