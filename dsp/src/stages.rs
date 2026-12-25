//! Track idle time for cascades with a variable number of active stages.

// One 10-bit increment on a 32-stage control. Join the two responses
// only in that small neighborhood of each integer. At the integer
// itself the original pole count is exact, including both endpoints.
fn stage_fraction(distance: f64) -> f64 {
    crate::math::smoothstep(distance * 32.)
}

/// A loop whose limit is a fractional depth runs one extra pole as
/// soon as that limit exceeds an integer.
pub fn ceiling_depth(depth: f64) -> f64 {
    let whole = depth.floor();
    whole + stage_fraction(depth - whole)
}

/// Stages selected by truncation join just below the integer, so
/// exact depths and the original maximum both stay unchanged.
pub fn floor_depth(depth: f64) -> f64 {
    let whole = depth.ceil();
    whole - stage_fraction(whole - depth)
}

/// Crossfade complete cascade outputs, never the input of a downstream
/// pole. Level i is the fraction routed through at least i + 1 stages.
/// These fractions remain ordered even when the request reverses, so the
/// differences between neighbors are nonnegative and sum to unity.
#[derive(Debug, Clone)]
pub struct Selection<const N: usize> {
    through: [f64; N],
    full: usize,
    end: usize,
    loaded: bool,
}

impl<const N: usize> Default for Selection<N> {
    fn default() -> Self {
        Self {
            through: [0.; N],
            full: 0,
            end: 0,
            loaded: false,
        }
    }
}

impl<const N: usize> Selection<N> {
    /// Advance once per sample and render through the last audible stage.
    #[inline]
    pub fn advance(&mut self, requested: usize, rate: f64) -> usize {
        let requested = requested.min(N);
        if !self.loaded {
            self.loaded = true;
            self.through[..requested].fill(1.);
            self.full = requested;
            self.end = requested;
        } else if requested != self.full || requested != self.end {
            self.full = self.full.min(requested);
            self.end = self.end.max(requested);
            let step = 500. / rate;
            for level in &mut self.through[self.full..requested] {
                *level = (*level + step).min(1.);
            }
            for level in &mut self.through[requested..self.end] {
                *level = (*level - step).max(0.);
            }
            while self.full < requested && self.through[self.full] == 1. {
                self.full += 1;
            }
            while self.end > requested && self.through[self.end - 1] == 0. {
                self.end -= 1;
            }
        }
        self.end
    }

    /// A partly selected final pole follows the same two-millisecond
    /// slope as its neighbors. Advance the integer span first so that
    /// earlier stages never receive less weight than later stages.
    #[inline]
    pub fn fractional(&mut self, depth: f64, rate: f64) -> usize {
        let whole = depth as usize;
        let target = depth - whole as f64;
        if target == 0. || whole >= N {
            return self.advance(whole, rate);
        }
        if self.full == whole && self.end == whole + 1 && self.through[whole] == target {
            return self.end;
        }
        let next = if self.loaded {
            let step = 500. / rate;
            let current = self.through[whole];
            target.clamp(current - step, current + step)
        } else {
            target
        };
        let end = self.advance(whole + 1, rate);
        self.through[whole] = next;
        self.full = self.full.min(whole);
        end
    }

    /// An integral target already selected in full needs no more
    /// crossfade steps until a control changes.
    pub fn holds(&self, depth: f64) -> bool {
        self.loaded && self.full == self.end && self.full as f64 == depth
    }

    pub(crate) fn settled(&self) -> bool {
        self.full == self.end
    }

    pub(crate) fn total(&self) -> f64 {
        self.full as f64 + self.through[self.full..self.end].iter().sum::<f64>()
    }

    /// Fraction to subtract when forming a weighted high-pass residual.
    #[inline]
    pub fn through(&self, stage: usize) -> f64 {
        self.through[stage]
    }

    /// Output weight after exactly `count` stages, including the dry tap.
    #[inline]
    pub fn weight(&self, count: usize) -> f64 {
        let before = if count == 0 {
            1.
        } else {
            self.through[count - 1]
        };
        let next = if count == self.end {
            0.
        } else {
            self.through[count]
        };
        before - next
    }

    /// A nonlinear cascade must run all the way through each audible tap
    /// before mixing. The first call loads the requested depth directly.
    #[inline]
    pub fn process(
        &mut self,
        requested: usize,
        rate: f64,
        input: [f64; 2],
        stage: impl FnMut(usize, [f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        self.process_mapped(requested, rate, input, stage, |_, frame| frame)
    }

    /// Apply polarity compensation or shaping only to the outgoing
    /// taps. Subsequent stages always receive the original signal.
    #[inline]
    pub fn process_mapped(
        &mut self,
        requested: usize,
        rate: f64,
        input: [f64; 2],
        mut stage: impl FnMut(usize, [f64; 2]) -> [f64; 2],
        map: impl Fn(usize, [f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        self.advance(requested, rate);
        self.taps(
            input,
            |i, frame, _| stage(i, frame),
            map,
            std::convert::identity,
        )
    }

    /// Taper cumulative contributions before differencing. The weights
    /// still telescope to unity during reversals and overlapping fades.
    #[inline]
    pub fn process_tapered(
        &mut self,
        requested: usize,
        rate: f64,
        input: [f64; 2],
        mut stage: impl FnMut(usize, [f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        self.advance(requested, rate);
        self.taps(
            input,
            |i, frame, _| stage(i, frame),
            |_, frame| frame,
            crate::math::smoothstep,
        )
    }

    /// Process a fractional final stage. A detector shared across
    /// stages can use the third argument to advance only in proportion
    /// to the fraction of audio passing through that stage.
    #[inline]
    pub fn process_fractional(
        &mut self,
        depth: f64,
        rate: f64,
        input: [f64; 2],
        stage: impl FnMut(usize, [f64; 2], f64) -> [f64; 2],
    ) -> [f64; 2] {
        self.process_fractional_mapped(depth, rate, input, stage, |_, frame| frame)
    }

    /// A high-gain cascade may overload before the final waveshaper.
    /// Apply that bounded output law to each selected tap before mixing.
    #[inline]
    pub fn process_fractional_mapped(
        &mut self,
        depth: f64,
        rate: f64,
        input: [f64; 2],
        stage: impl FnMut(usize, [f64; 2], f64) -> [f64; 2],
        map: impl Fn(usize, [f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        self.fractional(depth, rate);
        self.taps(input, stage, map, std::convert::identity)
    }

    #[inline]
    fn taps(
        &self,
        mut input: [f64; 2],
        mut stage: impl FnMut(usize, [f64; 2], f64) -> [f64; 2],
        map: impl Fn(usize, [f64; 2]) -> [f64; 2],
        curve: impl Fn(f64) -> f64,
    ) -> [f64; 2] {
        let end = self.end;
        for i in 0..self.full {
            input = stage(i, input, 1.);
        }
        if self.full == end {
            return map(end, input);
        }
        let mut previous = curve(self.through[self.full]);
        let mut output = map(self.full, input).map(|x| x * (1. - previous));
        for i in self.full..end {
            input = stage(i, input, self.through[i]);
            let next = if i + 1 == end {
                0.
            } else {
                curve(self.through[i + 1])
            };
            let weight = previous - next;
            previous = next;
            if weight > 0. {
                let tap = map(i + 1, input);
                for ch in 0..2 {
                    output[ch] += tap[ch] * weight;
                }
            }
        }
        output
    }
}

/// Retire a bypassed stage after this many consecutive idle frames.
pub const HISTORY_FRAMES: usize = 2048;

/// Decay over the quiet part of a short bypass. A stage idle for
/// [`HISTORY_FRAMES`] or more is already retired by [`Depth`].
#[inline]
pub(crate) fn release_gain(frames: usize) -> f64 {
    debug_assert!(frames < HISTORY_FRAMES);
    crate::math::release(1.0).powi(frames as i32)
}

/// Preserve an audible hold and its exponential return in seconds. Use
/// the original design sample rate as the second argument. Pure storage
/// guards can keep using the frame-counted methods.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    frames: usize,
    step: f64,
    retain: f64,
}

impl Hold {
    pub const ORIGINAL: Self = Self {
        frames: HISTORY_FRAMES,
        step: 1.,
        retain: 127. / 128.,
    };

    pub fn new(host_rate: f64, design_rate: f64) -> Self {
        if host_rate == design_rate {
            return Self::ORIGINAL;
        }
        let step = design_rate / host_rate;
        Self {
            frames: (HISTORY_FRAMES as f64 * host_rate / design_rate) as usize,
            step,
            retain: (127_f64 / 128.).powf(step),
        }
    }

    /// Elapsed design frames in one host interval.
    pub fn step(self) -> f64 {
        self.step
    }

    /// Retained fraction of a gain difference over one host interval.
    pub fn retention(self) -> f64 {
        self.retain
    }

    #[inline]
    pub fn release_to_unity(self, gain: f64) -> f64 {
        let difference = gain - 1.;
        if difference.abs() < 1e-12 {
            1.
        } else {
            1. + difference * self.retain
        }
    }
}

/// Count frames of sustained silence separately for each channel.
/// Preserve the ordinary tail for the first [`HISTORY_FRAMES`].
#[derive(Debug, Default, Clone)]
pub struct SilentFrames(usize);

impl SilentFrames {
    #[inline]
    pub(crate) fn advance(&mut self, sample: f64) -> usize {
        self.advance_while(sample.abs() < crate::noise::DENORMAL_THRESHOLD)
    }

    /// Return the consecutive quiet frames beyond the ordinary tail.
    /// A processor can define quiet at the input to its own detector.
    #[inline]
    pub fn advance_while(&mut self, quiet: bool) -> usize {
        self.advance_at(quiet, Hold::ORIGINAL)
    }

    /// Consecutive host frames beyond a physically calibrated hold.
    #[inline]
    pub fn advance_at(&mut self, quiet: bool, hold: Hold) -> usize {
        if !quiet {
            self.0 = 0;
            return 0;
        }
        self.0 = self.0.saturating_add(1);
        self.0.saturating_sub(hold.frames)
    }

    pub(crate) fn past_hold(&self) -> bool {
        self.past_hold_at(Hold::ORIGINAL)
    }

    pub(crate) fn past_hold_at(&self, timing: Hold) -> bool {
        self.0 > timing.frames
    }

    /// Count a whole block muted before the stage, without scanning the source.
    pub(crate) fn count_silence(&mut self, frames: usize) -> usize {
        self.count_silence_at(frames, Hold::ORIGINAL)
    }
    fn count_silence_at(&mut self, frames: usize, timing: Hold) -> usize {
        let hold = timing.frames.saturating_sub(self.0);
        self.0 = self.0.saturating_add(frames);
        frames.saturating_sub(hold)
    }

    fn ends_live_before(&self, input: &[f64], hold: Hold) -> bool {
        self.0.saturating_add(input.len()) <= hold.frames
            && input
                .last()
                .is_some_and(|x| x.abs() >= crate::noise::DENORMAL_THRESHOLD)
    }

    /// Count just the samples beyond the unmodified tail. This can span
    /// several separate quiet passages in a long buffer.
    pub fn count_block(&mut self, input: &[f64]) -> usize {
        self.count_block_at(input, Hold::ORIGINAL)
    }

    pub fn count_block_at(&mut self, input: &[f64], timing: Hold) -> usize {
        // A live final sample resets the timer. If even an all-zero
        // block couldn't have crossed the tail, no scan is needed.
        if self.ends_live_before(input, timing) {
            self.0 = 0;
            return 0;
        }
        let mut elapsed = 0;
        for chunk in input.chunks(timing.frames.max(1)) {
            let tail = quiet_tail(chunk);
            // A run starting inside this chunk cannot exceed the hold.
            // Only the leading run can count, and only the last carries.
            if tail == chunk.len() {
                elapsed += self.count_silence_at(tail, timing);
            } else {
                let hold = timing.frames.saturating_sub(self.0);
                if chunk.len() > hold {
                    let leading = chunk
                        .iter()
                        .take_while(|x| x.abs() < crate::noise::DENORMAL_THRESHOLD)
                        .count();
                    elapsed += leading.saturating_sub(hold);
                }
                self.0 = tail;
            }
        }
        elapsed
    }
}

// Test groups together so a long quiet tail has no per-frame dependency.
// Finish in the group containing the last live sample.
fn quiet_tail(mut input: &[f64]) -> usize {
    let len = input.len();
    while let Some((before, group)) = input.split_last_chunk::<16>() {
        if !group.iter().fold(true, |quiet, x| {
            quiet & (x.abs() < crate::noise::DENORMAL_THRESHOLD)
        }) {
            break;
        }
        input = before;
    }
    len - input.len()
        + input
            .iter()
            .rev()
            .take_while(|x| x.abs() < crate::noise::DENORMAL_THRESHOLD)
            .count()
}

/// Observe both channels before denormal protection adds noise.
/// Share one count across banks controlled by the same input.
#[derive(Debug, Default, Clone)]
pub struct StereoSilence([SilentFrames; 2]);

impl StereoSilence {
    /// Two series detectors see the same input while the intervening
    /// stage is bypassed. After their holds agree, scan silence just once.
    #[inline]
    pub fn count_shared(
        &mut self,
        other: &mut Self,
        input: [&[f64]; 2],
    ) -> ([usize; 2], [usize; 2]) {
        let together = self
            .0
            .iter()
            .zip(&other.0)
            .all(|(a, b)| a.0.min(HISTORY_FRAMES) == b.0.min(HISTORY_FRAMES));
        let quiet = self.count_block(input);
        if together {
            for (a, b) in self.0.iter().zip(&mut other.0) {
                b.0 = a.0;
            }
            (quiet, quiet)
        } else {
            (quiet, other.count_block(input))
        }
    }
    /// Skip per-frame observation when neither side can reach the end
    /// of the hold and the last live frame will reset both counters.
    #[cfg(test)]
    pub(crate) fn needs_scan(&mut self, [left, right]: [&[f64]; 2]) -> bool {
        self.needs_scan_at([left, right], Hold::ORIGINAL)
    }

    fn needs_scan_at(&mut self, [left, right]: [&[f64]; 2], hold: Hold) -> bool {
        if self.0[0].ends_live_before(left, hold) && self.0[1].ends_live_before(right, hold) {
            *self = Self::default();
            false
        } else {
            true
        }
    }

    /// Read silence before input noise is added. A short block ending
    /// in live audio cannot cross the hold, so the common path needs
    /// neither frame counters nor a release branch in its inner loop.
    #[inline]
    pub fn visit(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        process: impl FnMut(&mut f64, &mut f64, [bool; 2]),
    ) {
        self.visit_at(left, right, Hold::ORIGINAL, process);
    }

    /// As in [Self::visit], using a hold calibrated in seconds.
    #[inline]
    pub fn visit_at(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        hold: Hold,
        mut process: impl FnMut(&mut f64, &mut f64, [bool; 2]),
    ) {
        debug_assert_eq!(left.len(), right.len());
        if self.needs_scan_at([left, right], hold) {
            for (l, r) in left.iter_mut().zip(right) {
                let past_hold = std::array::from_fn(|ch| {
                    self.0[ch]
                        .advance_at([*l, *r][ch].abs() < crate::noise::DENORMAL_THRESHOLD, hold)
                        > 0
                });
                process(l, r, past_hold);
            }
        } else {
            for (l, r) in left.iter_mut().zip(right) {
                process(l, r, [false; 2]);
            }
        }
    }

    /// Count each side separately and flag any frame past both holds
    /// for a stereo-linked detector. The two counts alone cannot show
    /// whether the quiet intervals overlapped.
    pub fn count_linked(&mut self, [left, right]: [&[f64]; 2]) -> ([usize; 2], bool) {
        debug_assert_eq!(left.len(), right.len());
        let mut total = [0; 2];
        let mut linked = false;
        for (l, r) in left
            .chunks(HISTORY_FRAMES)
            .zip(right.chunks(HISTORY_FRAMES))
        {
            // In a block this short only the leading run on either side
            // can cross the hold. The counts start at these offsets.
            let [left_start, right_start] = self
                .0
                .each_ref()
                .map(|s| HISTORY_FRAMES.saturating_sub(s.0));
            let [left_count, right_count] = self.count_block([l, r]);
            total[0] += left_count;
            total[1] += right_count;
            let start = left_start.max(right_start);
            let end = (left_start + left_count).min(right_start + right_count);
            linked |= start < end;
        }
        (total, linked)
    }

    /// Count this frame only, for controls that ramp through the block.
    #[inline]
    pub fn count_frame(&mut self, input: [f64; 2]) -> [usize; 2] {
        std::array::from_fn(|ch| usize::from(self.0[ch].advance(input[ch]) > 0))
    }

    #[inline]
    pub fn count_block(&mut self, input: [&[f64]; 2]) -> [usize; 2] {
        self.count_block_at(input, Hold::ORIGINAL)
    }
    pub fn count_block_at(&mut self, [left, right]: [&[f64]; 2], timing: Hold) -> [usize; 2] {
        debug_assert_eq!(left.len(), right.len());
        [
            self.0[0].count_block_at(left, timing),
            self.0[1].count_block_at(right, timing),
        ]
    }
}

/// A single bypassable section, with no other stages in its bank.
#[derive(Debug, Default, Clone)]
pub struct Idle(usize);

impl Idle {
    /// Count inactive frames. Return true only on reactivation after at least 2,048 frames.
    pub fn expired_on_resume(&mut self, enabled: bool, frames: usize) -> bool {
        self.expired_at(enabled, frames, Hold::ORIGINAL)
    }
    pub fn expired_at(&mut self, enabled: bool, frames: usize, timing: Hold) -> bool {
        if enabled {
            std::mem::take(&mut self.0) >= timing.frames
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

/// A short delay line or FIR has no useful tap older than the
/// silence hold. Clear it once when a bypass would retain those taps.
/// An active channel continues to advance its own history.
#[derive(Debug, Default)]
pub struct TapIdle {
    idle: Idle,
    armed: [bool; 2],
}

impl TapIdle {
    /// Return the channels to clear before this block. The first
    /// active block after a long bypass always clears both channels.
    #[must_use]
    #[inline]
    pub fn retire(&mut self, active: bool, frames: usize, quiet: [usize; 2]) -> [bool; 2] {
        let reset = self.idle.expired_on_resume(active, frames);
        if active {
            for (armed, elapsed) in self.armed.iter_mut().zip(quiet) {
                *armed = elapsed < frames || (!reset && *armed);
            }
            [reset; 2]
        } else {
            std::array::from_fn(|ch| quiet[ch] > 0 && std::mem::take(&mut self.armed[ch]))
        }
    }
}

/// A short gap keeps live signal history. Only the portion beyond the
/// ordinary tail counts toward the quiet channel's release.
#[derive(Debug, Default, Clone)]
pub struct DampedIdle {
    idle: Idle,
    quiet: [usize; 2],
}

/// What a bypassable bank should do before processing this block.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub enum Resume {
    Hold,
    Release([usize; 2]),
    Reset,
}

impl Resume {
    /// For signal histories that use the ordinary release. A full
    /// reset can clear them without disturbing a running phase.
    pub(crate) fn gain(&self, ch: usize) -> Option<f64> {
        match self {
            Self::Reset => Some(0.),
            Self::Release(missed) if missed[ch] > 0 => Some(release_gain(missed[ch])),
            _ => None,
        }
    }
}

impl DampedIdle {
    /// Record the quiet portion of a bypass when its input only
    /// becomes available during rendering, after the block was prepared.
    #[inline]
    pub fn record_quiet(&mut self, quiet: [usize; 2]) {
        for (pending, elapsed) in self.quiet.iter_mut().zip(quiet) {
            *pending = pending.saturating_add(elapsed);
        }
    }

    #[inline]
    pub fn advance(&mut self, enabled: bool, frames: usize, quiet: [usize; 2]) -> Resume {
        self.advance_at(enabled, frames, quiet, Hold::ORIGINAL)
    }

    /// Pass quiet frames from StereoSilence::count_block_at with the same
    /// timing. Returned decay lengths remain in host frames so a filter
    /// can raise its current pole radius directly to that power.
    #[inline]
    pub fn advance_at(
        &mut self,
        enabled: bool,
        frames: usize,
        quiet: [usize; 2],
        timing: Hold,
    ) -> Resume {
        let reset = self.idle.expired_at(enabled, frames, timing);
        self.transition(enabled, quiet, reset)
    }

    /// Apply a suspended resonator's decay just before its next update.
    /// A block with no tick still advances the host-frame clock. When
    /// enabled, the normal gaps between ticks must leave the tail alone.
    #[inline]
    pub fn on_updates(
        &mut self,
        updates: crate::resample::Updates,
        enabled: bool,
        quiet: [usize; 2],
        mut release: impl FnMut(usize, f64),
    ) {
        let reset = updates.expired_on_resume(&mut self.idle, enabled);
        if enabled && !updates.has_tick() {
            return;
        }
        let resume = self.transition(enabled, quiet, reset);
        for ch in 0..2 {
            if let Some(gain) = resume.gain(ch) {
                release(ch, gain);
            }
        }
    }

    #[inline]
    fn transition(&mut self, enabled: bool, quiet: [usize; 2], reset: bool) -> Resume {
        if reset {
            self.quiet = [0; 2];
            return Resume::Reset;
        }
        if !enabled {
            self.record_quiet(quiet);
        } else if self.quiet != [0; 2] {
            return Resume::Release(std::mem::take(&mut self.quiet));
        }
        Resume::Hold
    }
}

/// Count the consecutive contributing stages produced by math::stage_mix.
#[inline]
pub fn count(levels: &[f64]) -> usize {
    levels.iter().take_while(|&&gain| gain > 0.).count()
}

/// History survives short depth changes. After 2,048 idle frames, reopening
/// a stage could replay stale audio. Track each falling edge
/// separately so modulating one stage does not keep deeper stages alive.
#[derive(Clone, Debug)]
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

    pub(crate) fn recent_end(&self) -> usize {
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
            for (stage, &since) in self.idle_since[..count]
                .iter()
                .enumerate()
                .skip(self.active)
            {
                if now.wrapping_sub(since) >= HISTORY_FRAMES {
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

    /// On a depth change, return the stages that missed quiet frames at
    /// the previous depth. Only still-valid histories need attenuation.
    #[inline]
    pub(crate) fn advance(
        &mut self,
        count: usize,
        frames: usize,
        quiet: [usize; C],
        retire: impl FnMut(usize),
    ) -> Option<(std::ops::Range<usize>, [usize; C])> {
        let previous = self.depth.active_count();
        let release = if count == previous {
            for (pending, elapsed) in self.pending.iter_mut().zip(quiet) {
                *pending = pending.saturating_add(elapsed);
            }
            None
        } else {
            let missed = std::mem::replace(&mut self.pending, quiet);
            if missed == [0; C] || previous == N {
                None
            } else {
                // Capture the range before advancing the clock. Retired
                // stages start at recent_end and reset on their next use.
                let idle = previous..self.depth.recent_end();
                (!idle.is_empty()).then_some((idle, missed))
            }
        };
        self.depth.advance(count, frames, retire);
        release
    }

    #[inline]
    pub(crate) fn prepare<'a, T: Default>(
        &mut self,
        stages: &'a mut [T; N],
        count: usize,
        frames: usize,
        quiet: [usize; C],
        mut attenuate: impl FnMut(&mut T, usize, f64),
    ) -> &'a mut [T] {
        if let Some((idle, missed)) =
            self.advance(count, frames, quiet, |i| stages[i] = T::default())
        {
            let idle = &mut stages[idle];
            for (ch, elapsed) in missed.into_iter().enumerate() {
                if elapsed > 0 {
                    let gain = release_gain(elapsed);
                    for stage in idle.iter_mut() {
                        attenuate(stage, ch, gain);
                    }
                }
            }
        }
        &mut stages[..count]
    }
}

/// Select a stereo cascade from the raw input before the noise guard.
/// Track silence independently on the two sides.
#[derive(Debug, Default)]
pub struct StereoDepth<const N: usize> {
    depth: DampedDepth<N, 2>,
    silence: StereoSilence,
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
        self.active_with(stages, count, [left, right], |pair, ch, gain| {
            attenuate(&mut pair[ch], gain);
        })
    }

    /// For stages that store both channels in a single value.
    #[inline]
    pub fn active_with<'a, T: Default>(
        &mut self,
        stages: &'a mut [T; N],
        count: usize,
        [left, right]: [&[f64]; 2],
        attenuate: impl FnMut(&mut T, usize, f64),
    ) -> &'a mut [T] {
        let quiet = self.silence.count_block([left, right]);
        self.depth
            .prepare(stages, count, left.len(), quiet, attenuate)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DampedIdle, Depth, HISTORY_FRAMES, Hold, Idle, Resume, SilentFrames, StereoSilence,
    };

    #[test]
    fn physical_hold_and_release_cross_the_same_boundaries_in_seconds() {
        for design in [44100., 48000., 96000.] {
            for rate in [44100., 48000., 88200., 96000., 176400., 192000.] {
                let hold = super::Hold::new(rate, design);
                let n = (HISTORY_FRAMES as f64 * rate / design) as usize;
                let mut timer = SilentFrames::default();
                for _ in 0..n {
                    assert_eq!(timer.advance_at(true, hold), 0);
                }
                assert_eq!(timer.advance_at(true, hold), 1);
                assert_eq!(timer.advance_at(false, hold), 0);
                let mut value = 0.;
                for _ in 0..(rate / 100.) as usize {
                    value = hold.release_to_unity(value);
                }
                let expected = 1. - (127_f64 / 128.).powf(design / 100.);
                assert!((value - expected).abs() < 1e-13);
            }
        }
    }

    #[test]
    fn depth_changes_mix_complete_taps_and_keep_unit_weight_on_reversal() {
        for rate in [44_100., 48_000., 96_000., 192_000.] {
            let mut taps = super::Selection::<5>::default();
            let process = |_: usize, [l, r]: [f64; 2]| [l * l, -r];
            assert_eq!(taps.process(1, rate, [0.5; 2], process), [0.25, -0.5]);
            let step = 500. / rate;
            let [l, r] = taps.process(4, rate, [0.5; 2], process);
            assert_eq!(l, 0.25 * (1. - step) + (1. / 65536.) * step);
            assert_eq!(r, -0.5 * (1. - step) + 0.5 * step);
            for request in [5, 0, 3, 2, 4, 1, 0, 5] {
                for _ in 0..37 {
                    let end = taps.advance(request, rate);
                    let weights = (0..=end).map(|i| taps.weight(i));
                    assert!(weights.clone().all(|w| (0. ..=1.).contains(&w)));
                    assert!((weights.sum::<f64>() - 1.).abs() < 1e-15);
                }
            }
            for _ in 0..=(rate * 0.002) as usize {
                taps.advance(0, rate);
            }
            assert_eq!(taps.process(0, rate, [0.5; 2], process), [0.5; 2]);
            assert!(taps.settled());
        }
    }

    #[test]
    fn tapered_layers_keep_unit_weight_through_reversals() {
        let mut layers = super::Selection::<20>::default();
        for count in [20, 0, 12, 1, 18, 5] {
            for _ in 0..31 {
                let frame = layers.process_tapered(count, 44100., [1., -1.], |_, frame| frame);
                assert!((frame[0] - 1.).abs() < 1e-15);
                assert!((frame[1] + 1.).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn fractional_depth_preserves_ordered_weights_during_reversals() {
        for rate in [44100., 96000., 192000.] {
            let mut taps = super::Selection::<5>::default();
            taps.fractional(0.5, rate);
            for request in [0.5, 5., 3.75, 0.1, 4.99, 1., 2.5] {
                for _ in 0..47 {
                    let before = taps.through;
                    let end = taps.fractional(request, rate);
                    let weights = (0..=end).map(|i| taps.weight(i));
                    assert!(weights.clone().all(|w| (0. ..=1.).contains(&w)));
                    assert!((weights.sum::<f64>() - 1.).abs() < 1e-15);
                    for (a, b) in before.into_iter().zip(taps.through) {
                        assert!((a - b).abs() <= 500. / rate + 1e-15);
                    }
                }
            }
            for _ in 0..=(rate * 0.002) as usize {
                taps.fractional(2.5, rate);
            }
            assert_eq!(taps.total(), 2.5);
            assert_eq!([taps.weight(2), taps.weight(3)], [0.5; 2]);
        }
    }

    #[test]
    fn a_linked_detector_requires_overlapping_quiet_frames() {
        let mut right = [0.; HISTORY_FRAMES];
        right[0] = 1.;
        for (left, expected) in [([0., 1.], false), ([0., 0.], true)] {
            let mut silence = super::StereoSilence::default();
            silence.count_linked([&[0.; HISTORY_FRAMES], &right]);
            let (counts, both) = silence.count_linked([&left, &[0.; 2]]);
            assert_eq!(counts, [if expected { 2 } else { 1 }, 1]);
            assert_eq!(both, expected);
        }
        let mut silence = super::StereoSilence::default();
        let signal = vec![0.; HISTORY_FRAMES * 2 + 1];
        let (counts, both) = silence.count_linked([signal.as_slice(); 2]);
        assert_eq!(counts, [HISTORY_FRAMES + 1; 2]);
        assert!(both);
    }

    #[test]
    fn silence_counts_agree_after_the_gate_and_input_timers_diverge() {
        let mut before = super::StereoSilence::default();
        let mut after = super::StereoSilence::default();
        let silence = [0.; HISTORY_FRAMES];
        let signal = [0.125; HISTORY_FRAMES];
        before.count_block([&signal, &silence]);
        after.count_block([&silence, &signal]);
        assert_eq!(
            before.count_shared(&mut after, [&silence, &silence]),
            ([0, HISTORY_FRAMES], [HISTORY_FRAMES, 0])
        );
        assert_eq!(
            before.count_shared(&mut after, [&[0., 0.], &[0., -0.125]]),
            ([2, 1], [2, 1])
        );
        assert_eq!(before.count_frame([0.; 2]), [1, 0]);
        assert_eq!(after.count_frame([0.; 2]), [1, 0]);
    }

    #[test]
    fn skipping_a_scan_preserves_both_timers_across_block_boundaries() {
        let mut silence = super::StereoSilence::default();
        let mut left = [0.; HISTORY_FRAMES];
        let mut right = left;
        left[15] = 1.;
        right[15] = -1.;
        assert!(!silence.needs_scan([&left[..16], &right[..16]]));
        left.fill(0.);
        right.fill(0.);
        assert!(silence.needs_scan([&left, &right]));
        for _ in 0..HISTORY_FRAMES {
            assert_eq!(silence.count_frame([0.; 2]), [0; 2]);
        }

        // Both sides end live, but the first quiet frame counts.
        left[1] = 1.;
        right[..2].fill(-1.);
        assert!(silence.needs_scan([&left[..2], &right[..2]]));
        assert_eq!(silence.count_frame([0., -1.]), [1, 0]);
        assert_eq!(silence.count_frame([1., -1.]), [0, 0]);
        assert!(!silence.needs_scan([&left[..2], &right[..2]]));
    }

    #[test]
    fn bypass_counts_only_skipped_samples_after_the_quiet_hold() {
        use super::{DampedIdle, Resume, StereoSilence};
        let mut idle = DampedIdle::default();
        let mut silence = StereoSilence::default();
        let mut block = |enabled, n, right| {
            let quiet =
                silence.count_block([&[0.; HISTORY_FRAMES][..n], &[right; HISTORY_FRAMES][..n]]);
            idle.advance(enabled, n, quiet)
        };
        assert_eq!(block(true, HISTORY_FRAMES - 1, 0.5), Resume::Hold);
        assert_eq!(block(false, 129, 0.5), Resume::Hold);
        assert_eq!(block(false, 256, 0.5), Resume::Hold);
        assert_eq!(block(true, 1, 0.5), Resume::Release([384, 0]));
        assert_eq!(block(true, 1, 0.5), Resume::Hold);
        assert_eq!(block(false, HISTORY_FRAMES, 0.), Resume::Hold);
        assert_eq!(block(true, 1, 0.), Resume::Reset);
        assert_eq!(block(true, 1, 0.), Resume::Hold);
    }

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
    fn counting_quiet_runs_matches_individual_frames() {
        let mut input = vec![0.; HISTORY_FRAMES * 2 + 17];
        for i in [0, 16, HISTORY_FRAMES - 1, HISTORY_FRAMES * 2 + 1] {
            input[i] = -crate::noise::DENORMAL_THRESHOLD;
        }
        input[HISTORY_FRAMES] = crate::noise::DENORMAL_THRESHOLD * 0.5;
        for size in [1, 15, 16, 17, 255, 2047, 2048, 2049, input.len()] {
            let mut block = SilentFrames::default();
            let mut scalar = SilentFrames::default();
            for samples in input.chunks(size) {
                let expected = samples.iter().filter(|&&x| scalar.advance(x) > 0).count();
                assert_eq!(block.count_block(samples), expected);
                assert_eq!(block.0, scalar.0);
            }
        }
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
    fn an_idle_filter_counts_real_time_but_releases_in_host_samples() {
        for rate in [44100, 48000, 96000, 192000] {
            let timing = Hold::new(rate as f64, 44_100.);
            let frames = HISTORY_FRAMES * rate / 44100;
            for split in [1, 197, 4096] {
                let mut silence = StereoSilence::default();
                let mut idle = DampedIdle::default();
                for n in [frames - 1, frames, 19] {
                    for block in vec![0.; n].chunks(split) {
                        let quiet = silence.count_block_at([block, block], timing);
                        assert_eq!(
                            idle.advance_at(false, block.len(), quiet, timing),
                            Resume::Hold
                        );
                    }
                    let expected = if n == frames {
                        Resume::Reset
                    } else if n == 19 {
                        Resume::Release([19; 2])
                    } else {
                        Resume::Hold
                    };
                    assert_eq!(idle.advance_at(true, 32, [0; 2], timing), expected);
                }
            }
        }
    }

    #[test]
    fn bypass_ages_only_while_the_stage_is_disabled() {
        let mut history = Idle::default();
        assert!(!history.expired_on_resume(false, 2047));
        assert!(!history.expired_on_resume(true, 4096));
        assert!(!history.expired_on_resume(false, 2000));
        assert!(!history.expired_on_resume(false, 48));
        assert!(history.expired_on_resume(true, 1));
        assert!(!history.expired_on_resume(true, 1));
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
    fn inactive_stages_reset_after_2048_frames() {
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

    #[test]
    fn block_visits_observe_the_same_quiet_frames_as_the_sample_clock() {
        let mut by_block = super::StereoSilence::default();
        let mut clock = super::StereoSilence::default();
        let mut at = 0;
        for n in [1, 17, 511, 1518, 2, 1024, 4097, 64, 127, 2048] {
            let mut l = vec![0.; n];
            let mut r = vec![0.; n];
            for i in 0..n {
                if (at + i) % 2051 == 0 {
                    l[i] = 0.25;
                }
                if (at + i) % 3211 == 0 {
                    r[i] = -0.25;
                }
            }
            by_block.visit(&mut l, &mut r, |left, right, past_hold| {
                assert_eq!(
                    past_hold,
                    clock.count_frame([*left, *right]).map(|n| n > 0),
                    "frame {at}"
                );
                at += 1;
            });
        }
    }

    #[test]
    fn short_taps_retire_once_per_quiet_channel() {
        let mut taps = super::TapIdle::default();
        let mut silence = super::StereoSilence::default();
        let mut run = |active, n, left, right| {
            let quiet = silence.count_block([&[left; 1024][..n], &[right; 1024][..n]]);
            taps.retire(active, n, quiet)
        };
        let keep = [false; 2];
        assert_eq!(run(true, 1, 0.25, -0.25), keep);
        assert_eq!(run(false, 1024, 0., -0.25), keep);
        assert_eq!(run(true, 1, 0., -0.25), keep);
        assert_eq!(run(false, 1023, 0., -0.25), keep);
        assert_eq!(run(false, 1, 0., -0.25), [true, false]);
        assert_eq!(run(true, 1, 0., -0.25), keep);
        assert_eq!(run(false, 1024, 0., -0.25), keep);
        // Live input arms the cleared channel again. A full bypass
        // must also retire the taps when neither channel is quiet.
        assert_eq!(run(true, 1, 0.25, -0.25), keep);
        for _ in 0..2 {
            assert_eq!(run(false, 1024, 0.25, -0.25), keep);
        }
        assert_eq!(run(true, 1, 0.25, -0.25), [true; 2]);
    }

    #[test]
    fn a_release_waits_for_the_first_tick_even_across_blocks() {
        let mut clock = crate::resample::Interpolator::default();
        clock.configure(4.);
        let mut idle = super::DampedIdle::default();
        let mut step = |frames, active, quiet| {
            let mut gains = [None; 2];
            idle.on_updates(clock.updates(frames), active, quiet, |ch, gain| {
                gains[ch] = Some(gain);
            });
            for _ in 0..frames {
                clock.advance();
            }
            gains
        };
        let keep = [None; 2];
        assert_eq!(step(128, false, [128, 0]), keep);
        for _ in 0..3 {
            assert_eq!(step(1, true, [1, 0]), keep);
        }
        // A constant-folded power may differ from the runtime result by
        // several ulps on arm64. One tick of decay changes the gain by
        // orders of magnitude more. Check the exact event independently.
        let [Some(gain), None] = step(1, true, [1, 0]) else {
            panic!("only the first channel should be released on this tick");
        };
        assert!(gain.to_bits().abs_diff(super::release_gain(128).to_bits()) <= 8);
        // Ordinary gaps between scheduled ticks do not incur decay.
        for _ in 0..8 {
            assert_eq!(step(1, true, [1, 0]), keep);
        }
        assert_eq!(step(HISTORY_FRAMES, false, [0; 2]), keep);
        assert_eq!(step(3, true, [0; 2]), keep);
        assert_eq!(step(1, true, [0; 2]), [Some(0.); 2]);
    }
}
