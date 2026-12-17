//! Track idle time for cascades with a variable number of active stages.

/// Retire a bypassed stage after this many consecutive idle frames.
pub const HISTORY_FRAMES: usize = 2048;

/// Decay over the quiet part of a short bypass. A stage idle for
/// [`HISTORY_FRAMES`] or more is already retired by [`Depth`].
#[inline]
pub(crate) fn release_gain(frames: usize) -> f64 {
    debug_assert!(frames < HISTORY_FRAMES);
    crate::math::release(1.0).powi(frames as i32)
}

/// Count frames of sustained silence separately for each channel.
/// Preserve the ordinary tail for the first [`HISTORY_FRAMES`].
#[derive(Debug, Default)]
pub struct SilentFrames(usize);

impl SilentFrames {
    #[inline]
    pub(crate) fn advance(&mut self, sample: f64) -> usize {
        if sample.abs() >= crate::noise::DENORMAL_THRESHOLD {
            self.0 = 0;
            return 0;
        }
        self.0 = self.0.saturating_add(1);
        self.0.saturating_sub(HISTORY_FRAMES)
    }

    /// Count just the samples beyond the unmodified tail. This can span
    /// several separate quiet passages in a long buffer.
    pub fn count_block(&mut self, input: &[f64]) -> usize {
        // A live final sample resets the timer. If even an all-zero
        // block couldn't have crossed the tail, no scan is needed.
        if self.0.saturating_add(input.len()) <= HISTORY_FRAMES
            && input
                .last()
                .is_some_and(|x| x.abs() >= crate::noise::DENORMAL_THRESHOLD)
        {
            self.0 = 0;
            return 0;
        }
        let mut elapsed = 0;
        for &sample in input {
            if self.advance(sample) > 0 {
                elapsed += 1;
            }
        }
        elapsed
    }
}

/// A single bypassable section, with no other stages in its bank.
#[derive(Debug, Default)]
pub struct Idle(usize);

impl Idle {
    /// True on the first active block after the old state has expired.
    pub fn resumed(&mut self, enabled: bool, frames: usize) -> bool {
        if enabled {
            self.visit(0, 0)
        } else {
            self.0 = self.0.saturating_add(frames);
            false
        }
    }

    /// A regular sequence of updates can leave idle frames at either
    /// end of a block. Only the leading gap belongs to the previous run.
    pub(crate) fn visit(&mut self, before: usize, after: usize) -> bool {
        std::mem::replace(&mut self.0, after).saturating_add(before) >= HISTORY_FRAMES
    }
}

/// Count the consecutive contributing stages produced by math::stage_mix.
#[inline]
pub fn count(levels: &[f64]) -> usize {
    levels.iter().take_while(|&&gain| gain > 0.).count()
}

/// History survives short depth changes. After 2,048 idle frames, reopening
/// the stage would replay part of an earlier note. Track each falling edge
/// separately so modulating one stage does not keep deeper stages alive.
#[derive(Debug)]
pub struct Depth<const N: usize> {
    active: usize,
    frame: usize,
    idle_since: [usize; N],
}

impl<const N: usize> Default for Depth<N> {
    fn default() -> Self {
        Self {
            active: 0,
            frame: 0,
            idle_since: [0; N],
        }
    }
}

impl<const N: usize> Depth<N> {
    /// Number of stages in the last block, or zero before the first block.
    pub fn active_count(&self) -> usize {
        self.active
    }

    /// Select a prefix of independently resettable stages for this block.
    /// Call once per sample instead if the depth is being ramped.
    #[inline]
    pub fn active<'a, T: Default>(
        &mut self,
        stages: &'a mut [T; N],
        count: usize,
        frames: usize,
    ) -> &'a mut [T] {
        self.advance(count, frames, |i| stages[i] = T::default());
        &mut stages[..count]
    }

    /// Split off the recently bypassed stages that can still reopen
    /// with their history. Expired stages reset on the next rising edge.
    pub(crate) fn split<'a, T: Default>(
        &mut self,
        stages: &'a mut [T; N],
        count: usize,
        frames: usize,
    ) -> (&'a mut [T], &'a mut [T]) {
        self.advance(count, frames, |i| stages[i] = T::default());
        let end = self.recent_end();
        stages[..end].split_at_mut(count)
    }

    fn recent_end(&self) -> usize {
        (self.active..N)
            .find(|&i| self.frame.wrapping_sub(self.idle_since[i]) >= HISTORY_FRAMES)
            .unwrap_or(N)
    }

    /// Use a custom reset when a stage also stores tuning or spans multiple banks.
    #[inline]
    pub fn advance(&mut self, count: usize, frames: usize, retire: impl FnMut(usize)) {
        self.advance_after_gap(count, 0, frames, retire);
    }

    /// Count host frames between updates. A falling edge makes the previous
    /// update the last use, while a rising edge includes the gap before it.
    #[inline]
    pub(crate) fn advance_after_gap(
        &mut self,
        count: usize,
        gap: usize,
        frames: usize,
        mut retire: impl FnMut(usize),
    ) {
        let now = self.frame.wrapping_add(gap);
        if count < self.active {
            self.idle_since[count..self.active].fill(self.frame);
        } else {
            for stage in self.active..count {
                if now.wrapping_sub(self.idle_since[stage]) >= HISTORY_FRAMES {
                    retire(stage);
                }
            }
        }
        self.active = count;
        self.frame = now.wrapping_add(frames);
    }
}

/// A variable cascade whose idle poles release during sustained silence.
/// All skipped poles share the same quiet intervals at a given depth.
/// Accumulate one counter per channel until the depth changes, so splitting
/// the buffer never rounds a gain twice.
#[derive(Debug)]
pub(crate) struct DampedDepth<const N: usize, const C: usize> {
    depth: Depth<N>,
    pending: [usize; C],
}

impl<const N: usize, const C: usize> Default for DampedDepth<N, C> {
    fn default() -> Self {
        Self {
            depth: Depth::default(),
            pending: [0; C],
        }
    }
}

impl<const N: usize, const C: usize> DampedDepth<N, C> {
    pub(crate) fn active_count(&self) -> usize {
        self.depth.active_count()
    }

    #[inline]
    pub(crate) fn prepare<'a, T: Default>(
        &mut self,
        stages: &'a mut [T; N],
        count: usize,
        frames: usize,
        quiet: [usize; C],
        attenuate: impl FnMut(&mut T, usize, f64),
    ) -> &'a mut [T] {
        if count != self.depth.active_count() {
            self.release_idle(stages, attenuate);
            self.pending = quiet;
        } else {
            for (pending, elapsed) in self.pending.iter_mut().zip(quiet) {
                *pending = pending.saturating_add(elapsed);
            }
        }
        self.depth.active(stages, count, frames)
    }

    fn release_idle<T>(&self, stages: &mut [T; N], mut attenuate: impl FnMut(&mut T, usize, f64)) {
        if self.pending == [0; C] {
            return;
        }
        // Use the previous depth before new poles are activated.
        let idle = &mut stages[self.depth.active_count()..self.depth.recent_end()];
        if idle.is_empty() {
            return;
        }
        for (ch, elapsed) in self.pending.into_iter().enumerate() {
            if elapsed == 0 {
                continue;
            }
            let gain = release_gain(elapsed);
            for stage in idle.iter_mut() {
                attenuate(stage, ch, gain);
            }
        }
    }
}

/// Select a stereo cascade from the raw input before the noise guard.
/// Track silence independently on the two sides.
#[derive(Debug, Default)]
pub struct StereoDepth<const N: usize> {
    depth: DampedDepth<N, 2>,
    silence: [SilentFrames; 2],
}

impl<const N: usize> StereoDepth<N> {
    pub(crate) fn active_count(&self) -> usize {
        self.depth.active_count()
    }

    /// Release the idle poles of each quiet channel when depth changes.
    #[inline]
    pub fn active<'a, T: Default>(
        &mut self,
        stages: &'a mut [[T; 2]; N],
        count: usize,
        [left, right]: [&[f64]; 2],
        mut attenuate: impl FnMut(&mut T, f64),
    ) -> &'a mut [[T; 2]] {
        debug_assert_eq!(left.len(), right.len());
        let quiet = [
            self.silence[0].count_block(left),
            self.silence[1].count_block(right),
        ];
        self.depth
            .prepare(stages, count, left.len(), quiet, |pair, ch, gain| {
                attenuate(&mut pair[ch], gain);
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Depth, HISTORY_FRAMES, Idle, SilentFrames};

    #[test]
    fn partial_reopening_releases_only_the_quiet_channel() {
        fn render(chunks: &[usize]) -> [[f64; 2]; 3] {
            let mut depth = super::DampedDepth::default();
            let mut stages = [[0.5; 2]; 3];
            let mut step = |count, frames, quiet| {
                depth.prepare(&mut stages, count, frames, [quiet, 0], |stage, ch, gain| {
                    stage[ch] *= gain;
                });
            };
            step(3, 1, 0);
            for &n in chunks {
                step(1, n, n);
            }
            step(2, 1, 0);
            step(3, 1, 0);
            stages
        }
        let whole = render(&[2047]);
        assert_eq!(render(&[17, 2030]), whole);
        assert_eq!(whole[0], [0.5; 2]);
        assert!((5e-8..6e-8).contains(&whole[1][0]));
        assert_eq!(whole[1][1], 0.5);
        assert_eq!(whole[2], [0.; 2]);
    }

    #[test]
    fn a_live_last_sample_does_not_hide_an_earlier_expired_tail() {
        let mut counter = SilentFrames::default();
        assert_eq!(counter.count_block(&[0.; HISTORY_FRAMES - 2]), 0);
        assert_eq!(counter.count_block(&[0., 1.]), 0);
        assert_eq!(counter.count_block(&[0.; HISTORY_FRAMES]), 0);
        assert_eq!(counter.count_block(&[0., 1.]), 1);
        assert_eq!(counter.count_block(&[]), 0);
        assert_eq!(counter.advance(0.), 0);
    }

    #[test]
    fn silence_counts_multiple_gaps_across_arbitrary_block_boundaries() {
        let mut counter = SilentFrames::default();
        let mut input = vec![0.; 2 * HISTORY_FRAMES + 13];
        input[HISTORY_FRAMES + 5] = 1.;
        // Five frames beyond the first tail, seven beyond the second.
        assert_eq!(counter.count_block(&input), 12);
        assert_eq!(counter.advance(0.), 8);
        for len in [1, 53, 1024, 2048, 4096] {
            let mut split = SilentFrames::default();
            let total: usize = input
                .chunks(len)
                .map(|block| split.count_block(block))
                .sum();
            assert_eq!(total, 12, "block length {len}");
        }
    }

    #[test]
    fn an_expired_stage_needs_no_more_decay_before_its_next_reset() {
        let mut depth = Depth::<4>::default();
        let mut stages = [1, 2, 3, 4];
        depth.split(&mut stages, 4, 1);
        assert_eq!(depth.split(&mut stages, 3, 1024).1, [4]);
        assert_eq!(depth.split(&mut stages, 1, 1023).1, [2, 3, 4]);
        assert_eq!(depth.split(&mut stages, 1, 1).1, [2, 3]);
        assert_eq!(depth.split(&mut stages, 4, 1).0, [1, 2, 3, 0]);
    }

    #[test]
    fn bypass_ages_only_while_the_stage_is_disabled() {
        let mut history = Idle::default();
        assert!(!history.resumed(false, 2047));
        assert!(!history.resumed(true, 4096));
        assert!(!history.resumed(false, 2000));
        assert!(!history.resumed(false, 48));
        assert!(history.resumed(true, 1));
        assert!(!history.resumed(true, 1));
    }

    #[test]
    fn idle_time_is_per_stage_and_independent_of_block_size() {
        let mut depth = Depth::<3>::default();
        let mut expired = Vec::new();
        let mut process = |count, frames| depth.advance(count, frames, |stage| expired.push(stage));
        process(3, 64);
        process(1, 1024);
        process(2, 1);
        process(0, 1023);
        process(3, 256);
        assert_eq!(expired, [2]);
    }

    #[test]
    fn a_short_gap_preserves_a_note_but_a_long_gap_forgets_it() {
        for frames in [1, 2047, 2048, 4096] {
            let mut depth = Depth::default();
            let mut stages = [0; 3];
            depth
                .active(&mut stages, 3, 123)
                .copy_from_slice(&[1, 2, 3]);
            depth.active(&mut stages, 1, frames);
            let restored = depth.active(&mut stages, 3, 1);
            assert_eq!(restored, if frames < 2048 { [1, 2, 3] } else { [1, 0, 0] });
        }
    }
}
