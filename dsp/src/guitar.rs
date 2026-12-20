//! The guitar models split each stage into successive residual bands.
use crate::{
    filters::angle::{Bank, Pole},
    stages::{Depth, SilentFrames, release_gain},
};

pub mod amp;

/// Each partial sum feeds the next nonlinear stage. Replacing just the
/// residual poles changes the result again at every stage. The detector,
/// speaker and clip histories all use the same 44.1 kHz design interval.
pub type Voiced<T> = crate::resample::Serial<T, 10, 44100>;

/// The gate listens to the original input. The loudspeaker and
/// distortion stages receive the band-limited signal at the same time.
/// Otherwise the leading edge of an above-threshold attack can fall
/// below the threshold, changing the hold for the entire first cycle.
#[derive(Debug, Default)]
pub struct Gated<T> {
    voice: T,
    clock: crate::resample::Parallel<([f32; 10], [f64; 2])>,
}

pub trait GatedVoice: Default + Send {
    fn reset(&mut self);
    fn render(
        &mut self,
        precision: crate::Precision,
        controls: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
        detector: Option<[f64; 2]>,
    );
}

impl<T: GatedVoice> crate::Kernel<10> for Gated<T> {
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            voice: Default::default(),
            clock: crate::resample::Parallel::prepared(c),
        }
    }
    fn reset(&mut self) {
        self.voice.reset();
        self.clock.reset();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        controls: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.clock.start_at_zero(rate);
        if rate == 44_100. {
            self.voice.render(precision, controls, left, right, None);
            return;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            if let Some(([x, y], (p, key))) = self.clock.capture(raw, [0.; 2], (*controls, raw)) {
                let (mut a, mut b) = ([x], [y]);
                self.voice
                    .render(crate::Precision::Double, &p, &mut a, &mut b, Some(key));
                self.clock.push([a[0], b[0]]);
            }
            [*l, *r] = self.clock.frame().0;
        }
    }
}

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

    /// The fixed Deluxe2 banks can cancel completely at neutral settings
    /// while their slowest residual poles still hold signal. Preserve the
    /// first 2048 design frames, then discharge both pole coordinates per
    /// silent channel. Ramp in the damping over 64 frames for audible
    /// tails. A faster release than the bypassed banks is needed because
    /// these histories keep driving up to 14 active nonlinear stages.
    /// Both models run on their 44.1 kHz design grid. Call instead of
    /// [`Self::prepare`] on fixed-depth banks.
    #[inline]
    pub fn discharge(&mut self, input: [f64; 2]) {
        for (ch, x) in input.into_iter().enumerate() {
            let age = self.silence[ch].advance(x);
            if (1..=1536).contains(&age) {
                let gain = if age == 1536 {
                    0.
                } else {
                    1. - age.min(64) as f64 / 2048.
                };
                for stage in &mut self.stages {
                    for band in stage {
                        band[ch].attenuate(gain);
                    }
                }
            }
        }
    }

    /// Stagger successive frames by a stage so their pole recurrences
    /// can run independently. Each stage still sees both frames in order.
    /// The two Deluxe2 models shape before the split and use decorrelated
    /// guards. ChimeyDeluxe compresses after each split.
    /// A discharge affects all stages at a particular frame, so use the
    /// original sample order whenever a channel may be decaying.
    #[inline]
    pub fn cascade<
        const DELUXE2: bool,
        const DECORRELATED: bool,
        F: FnMut(usize, [f64; 2]) -> [f64; 2],
    >(
        &mut self,
        noise: &crate::noise::Stereo,
        left: &mut [f64],
        right: &mut [f64],
        count: usize,
        (gains, frequency, tuning): (&[f64], f64, f64),
        mut shape: F,
    ) {
        // Preview the same guards used on input. The output pass below
        // advances the original generators exactly once for each frame.
        let mut seeds = noise.clone();
        if count == 0
            || left.len() == 1
            || (DELUXE2
                && left
                    .iter()
                    .chain(right.iter())
                    .any(|x| x.abs() < crate::noise::DENORMAL_THRESHOLD))
        {
            for (l, r) in left.iter_mut().zip(right) {
                if DELUXE2 {
                    self.discharge([*l, *r]);
                }
                let mut frame = seeds.high_gain_input(*l, *r);
                for stage in 0..count {
                    if DELUXE2 {
                        frame = shape(stage, frame);
                    }
                    frame = self.equalize(stage, frame, gains, frequency, tuning);
                    if !DELUXE2 {
                        frame = shape(stage, frame);
                    }
                }
                [*l, *r] = frame;
                if DECORRELATED {
                    seeds.advance_decorrelated();
                } else {
                    seeds.advance();
                }
            }
            return;
        }
        if DELUXE2 {
            self.silence = Default::default();
        }
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            [*l, *r] = seeds.high_gain_input(*l, *r);
            if DECORRELATED {
                seeds.advance_decorrelated();
            } else {
                seeds.advance();
            }
        }
        let step = |eq: &mut Self, stage: usize, mut frame, shape: &mut F| {
            if DELUXE2 {
                frame = shape(stage, frame);
            }
            frame = eq.equalize(stage, frame, gains, frequency, tuning);
            if !DELUXE2 {
                frame = shape(stage, frame);
            }
            frame
        };
        for (l, r) in left.chunks_mut(2).zip(right.chunks_mut(2)) {
            let mut x = step(self, 0, [l[0], r[0]], &mut shape);
            if l.len() == 1 {
                for stage in 1..count {
                    x = step(self, stage, x, &mut shape);
                }
                [l[0], r[0]] = x;
                continue;
            }
            let mut y = [l[1], r[1]];
            for stage in 1..count {
                if DELUXE2 {
                    x = shape(stage, x);
                    y = shape(stage - 1, y);
                }
                let mut sum_x = [0.; 2];
                let mut sum_y = [0.; 2];
                let mut f = frequency;
                let (previous, current) = self.stages.split_at_mut(stage);
                let earlier = &mut current[0];
                let later = &mut previous[stage - 1];
                for i in 0..N {
                    for ch in 0..2 {
                        let a = earlier[i][ch].filter(x[ch], f);
                        let b = later[i][ch].filter(y[ch], f);
                        sum_x[ch] += (x[ch] - a) * gains[i];
                        sum_y[ch] += (y[ch] - b) * gains[i];
                        x[ch] = a;
                        y[ch] = b;
                    }
                    f *= tuning;
                }
                x = std::array::from_fn(|ch| sum_x[ch] + x[ch] * gains[N]);
                y = std::array::from_fn(|ch| sum_y[ch] + y[ch] * gains[N]);
                if !DELUXE2 {
                    x = shape(stage, x);
                    y = shape(stage - 1, y);
                }
            }
            [l[0], r[0]] = x;
            [l[1], r[1]] = step(self, count - 1, y, &mut shape);
        }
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
            let gain = release_gain(frames);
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
        self.prepare_at(low, high, frames, quiet, 44100.);
    }

    pub fn prepare_at(&mut self, low: f64, high: f64, frames: usize, quiet: usize, rate: f64) {
        self.low.prepare_at(low, frames, quiet, rate);
        self.high.prepare_at(high, frames, quiet, rate);
    }

    #[inline]
    pub fn process(&mut self, x: f64) -> f64 {
        let (treble, _) = self.low.split(x);
        self.high.split(treble).1
    }
}

pub use crate::gate::ZeroCrossing as Gate;

#[cfg(test)]
mod tests {
    use super::*;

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
            speaker.prepare(0., reduced, 16_384, 16_384 - crate::stages::HISTORY_FRAMES);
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
    fn fixed_cascades_preserve_stage_history_and_release_on_odd_blocks() {
        fn compare<const DELUXE2: bool>() {
            const STAGES: usize = 5;
            let mut serial = Stack::<3, STAGES>::default();
            let mut batched = Stack::<3, STAGES>::default();
            let mut expected = [[0.; 2]; STAGES];
            let mut actual = expected;
            let mut seeds = crate::noise::Stereo { left: 1, right: 1 };
            let gains = [1.2, 0.75, 1.1, 0.5];
            let shape = |last: &mut [f64; 2], input: [f64; 2]| {
                let prior = std::mem::replace(last, input);
                std::array::from_fn(|ch| input[ch] * 0.75 - prior[ch] * 0.25)
            };
            for (len, quiet) in [
                (17, false),
                (1, false),
                (32, false),
                (3639, true),
                (11, false),
            ] {
                let mut left: Vec<f64> = (0..len)
                    .map(|i| if quiet { 0. } else { (i as f64 + 0.25).sin() })
                    .collect();
                let mut right: Vec<f64> = (0..len).map(|i| (i as f64).cos()).collect();
                let raw = (left.clone(), right.clone());
                batched.cascade::<DELUXE2, DELUXE2, _>(
                    &seeds,
                    &mut left,
                    &mut right,
                    STAGES,
                    (&gains, 0.91, 0.62),
                    |stage, frame| shape(&mut actual[stage], frame),
                );
                for i in 0..len {
                    let input = [raw.0[i], raw.1[i]];
                    if DELUXE2 {
                        serial.discharge(input);
                    }
                    let mut frame = seeds.high_gain_input(input[0], input[1]);
                    for (stage, history) in expected.iter_mut().enumerate() {
                        if DELUXE2 {
                            frame = shape(history, frame);
                        }
                        frame = serial.equalize(stage, frame, &gains, 0.91, 0.62);
                        if !DELUXE2 {
                            frame = shape(history, frame);
                        }
                    }
                    assert_eq!(
                        frame.map(f64::to_bits),
                        [left[i], right[i]].map(f64::to_bits)
                    );
                    if DELUXE2 {
                        seeds.advance_decorrelated();
                    } else {
                        seeds.advance();
                    }
                }
            }
        }
        compare::<true>();
        compare::<false>();
    }

    #[test]
    fn fixed_stack_preserves_the_attack_and_live_lane_during_discharge() {
        let mut stack = Stack::<1, 1>::default();
        let mut comparison = Pole::default();
        for frame in 0..=3584 {
            let input = if frame == 0 { 0.25 } else { 0. };
            stack.discharge([input, 0.25]);
            let [quiet, live] = stack.equalize(0, [input; 2], &[0., 1.], 0.0005, 1.);
            let unchanged = comparison.filter(input, 0.0005);
            assert_eq!(live, unchanged);
            if frame <= crate::stages::HISTORY_FRAMES {
                assert_eq!(quiet, unchanged);
            }
            if frame == 3584 {
                assert_ne!(live, 0.);
                assert_eq!(quiet, 0.);
            }
        }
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
