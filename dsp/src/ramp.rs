//! Parameter ramps over a host block or a specified number of samples.
//! The first sample takes one step and the last reaches the target.
mod continuous;
pub(crate) use continuous::Retarget;
pub use continuous::{
    AfterQuiet, Batched, Continuous, Level, Levels, Reversible, Segment, Segments,
};

/// Both ramps turn back together after the first isolated reversal.
/// Only use where the remaining excursion would change a live detector,
/// a nonlinear filter or an audible high-gain return.
pub type Retraced<T, const N: usize, const MASK: u64 = { u64::MAX }> =
    Continuous<T, N, MASK, Reversible<MASK>>;

/// Taper the active circuit down to bypass inside the first step
/// of a seven-bit controller. Preserve the full response at every
/// nonzero MIDI value. Host automation can land anywhere in between.
#[inline]
pub fn engagement(distance: f64) -> f64 {
    crate::math::smoothstep(distance * 127.)
}

#[derive(Debug, Clone, Copy)]
pub struct Ramp {
    remaining: f64,
    pub(crate) partial_end: bool,
}

impl Ramp {
    /// Use the target directly when a physical-time control trajectory
    /// has already reached the coefficient stage. A second ramp tied to
    /// the current slice would make the result depend on partitioning.
    pub const END: Self = Self {
        remaining: 0.,
        partial_end: false,
    };

    /// Interpolate a pair of endpoints using an existing physical-time
    /// envelope. Zero selects the target, one the initial value.
    #[inline]
    pub fn from_remaining(remaining: f64) -> Self {
        debug_assert!((0.0..=1.0).contains(&remaining));
        Self {
            remaining,
            ..Self::END
        }
    }

    /// Evaluate a precomputed difference (previous minus target).
    #[inline]
    pub(crate) fn at_delta(self, target: f64, difference: f64) -> f64 {
        difference.mul_add(self.remaining, target)
    }

    #[inline]
    pub fn between(self, previous: f64, target: f64) -> f64 {
        // Keep this form to preserve rounding in automated filter coefficients.
        previous * self.remaining + target * (1.0 - self.remaining)
    }

    /// Hold an unchanged phase increment or gain exactly. Rounding in a
    /// constant ramp can move a delay tick or a phase wrap by a whole frame.
    #[inline]
    pub fn between_or_hold(self, previous: f64, target: f64) -> f64 {
        if previous == target {
            target
        } else {
            self.between(previous, target)
        }
    }
}

/// The portion of a host callback covered by the next render. A control
/// starts at its last rendered value and reaches the target on the last
/// sample of the callback, even if a later edit splits the slice again.
#[derive(Debug, Clone, Copy, Default)]
pub struct Span {
    tail: usize,
    total: usize,
}

impl Span {
    pub fn take(tail: &mut usize, len: usize) -> Self {
        Self::new(std::mem::take(tail), len)
    }

    fn new(tail: usize, len: usize) -> Self {
        Self {
            tail,
            total: len.saturating_add(tail).max(1),
        }
    }

    fn step(self, index: usize) -> Ramp {
        Ramp {
            remaining: index.saturating_add(self.tail) as f64 / self.total as f64,
            partial_end: index == 0 && self.tail != 0,
        }
    }

    /// The last sample to retain as the starting point for the next segment.
    pub fn partial_end(self) -> Option<Ramp> {
        (self.tail != 0).then(|| self.step(0))
    }

    /// Commit the position actually reached, keeping both endpoints available
    /// to the rendering loop. A first block starts at the loaded setting.
    pub fn retarget<T: Copy>(
        self,
        previous: &mut Option<T>,
        target: T,
        interpolate: impl FnOnce(T, T, Ramp) -> T,
    ) -> T {
        let start = previous.unwrap_or(target);
        *previous = Some(
            self.partial_end()
                .map_or(target, |r| interpolate(start, target, r)),
        );
        start
    }

    #[inline]
    pub fn frames<'a>(
        self,
        left: &'a mut [f64],
        right: &'a mut [f64],
    ) -> impl Iterator<Item = (&'a mut f64, &'a mut f64, Ramp)> {
        self.mono_frames(left)
            .zip(right)
            .map(|((l, ramp), r)| (l, r, ramp))
    }

    #[inline]
    pub fn mono_frames(self, samples: &mut [f64]) -> impl Iterator<Item = (&mut f64, Ramp)> {
        let len = samples.len();
        samples
            .iter_mut()
            .zip((0..len).rev().map(move |index| self.step(index)))
    }
}

#[inline]
pub fn frames<'a>(
    left: &'a mut [f64],
    right: &'a mut [f64],
) -> impl Iterator<Item = (&'a mut f64, &'a mut f64, Ramp)> {
    Span::new(0, left.len()).frames(left, right)
}

/// Interpolate over one channel, taking the first step on its first sample.
#[inline]
pub fn mono_frames(samples: &mut [f64]) -> impl Iterator<Item = (&mut f64, Ramp)> {
    Span::new(0, samples.len()).mono_frames(samples)
}

/// The most recent block targets. The first call supplies both endpoints
/// so loading a preset cannot turn into a fade from the factory values.
#[derive(Debug, Default)]
pub struct Targets<const N: usize>(Option<[f64; N]>);

impl<const N: usize> Targets<N> {
    pub fn update(&mut self, target: [f64; N]) -> Block<N> {
        self.update_in(Span::default(), target)
    }

    pub fn update_in(&mut self, span: Span, target: [f64; N]) -> Block<N> {
        let start = span.retarget(&mut self.0, target, |a, b, r| {
            std::array::from_fn(|i| r.between_or_hold(a[i], b[i]))
        });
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
    /// Values that stay fixed through this block, for setup such as
    /// computing a quantizer scale once before the first sample.
    #[inline]
    pub fn stationary(&self) -> [Option<f64>; N] {
        std::array::from_fn(|i| (self.start[i] == self.target[i]).then_some(self.target[i]))
    }

    /// Interpolate moving controls without rounding stationary ones.
    #[inline]
    pub fn at_or_hold(&self, frame: Ramp) -> [f64; N] {
        std::array::from_fn(|i| frame.between_or_hold(self.start[i], self.target[i]))
    }

    #[inline]
    pub fn at(&self, frame: Ramp) -> [f64; N] {
        std::array::from_fn(|i| frame.between(self.start[i], self.target[i]))
    }
}

/// A reversible two-millisecond crossfade for binary internal switches.
/// Start at the loaded setting. A reversal changes direction from the
/// current weight and cannot restart a full-scale transition.
#[derive(Debug, Default, Clone, Copy)]
pub struct Switch(Option<f64>);

impl Switch {
    #[inline]
    pub fn advance(&mut self, on: bool, rate: f64) -> f64 {
        self.toward(f64::from(on), rate)
    }

    /// Keep the outgoing clock running until its contribution has
    /// fallen to the requested level.
    #[inline]
    pub(crate) fn fading_out(&self, target: f64) -> bool {
        self.0.is_some_and(|level| target < level)
    }

    /// Limit a partial engagement to the same slope as a full switch.
    #[inline]
    pub fn toward(&mut self, target: f64, rate: f64) -> f64 {
        let level = self.0.get_or_insert(target);
        if *level != target {
            let step = 500. / rate;
            *level = if *level < target {
                (*level + step).min(target)
            } else {
                (*level - step).max(target)
            };
        }
        *level
    }
}

/// One-pole control smoothing in Capacitor, VoiceTrick and Tremolo.
/// A larger move shortens the time constant. Repeating a target at a
/// host buffer boundary must leave that time constant alone.
#[derive(Debug, Default)]
pub struct Chase {
    current: f64,
    target: f64,
    weight: f64,
    base_weight: f64,
    rate: f64,
    initialized: bool,
}

impl Chase {
    pub fn set(&mut self, target: f64) {
        self.set_at(target, 44100.);
    }

    pub fn set_at(&mut self, target: f64, rate: f64) {
        if !self.initialized {
            self.initialized = true;
            self.current = target;
        } else if target != self.target {
            self.base_weight = 300. / ((self.target - target).abs() + 1.);
        }
        if self.target != target || rate != self.rate {
            self.rate = rate;
            let weight = self.base_weight;
            // With constant controls the remaining error decays by
            // weight/(weight+1) per sample. Match that decay in seconds.
            self.weight = if weight == 0. || rate == 44100. {
                weight
            } else {
                (weight.recip().ln_1p() * (44100. / rate)).exp_m1().recip()
            };
        }
        self.target = target;
    }

    #[inline]
    pub fn advance(&mut self) -> f64 {
        if self.current != self.target {
            self.current = (self.current * self.weight + self.target) / (self.weight + 1.);
            // A decay to zero would eventually stall at a subnormal value.
            if self.target == 0. {
                self.current = crate::noise::flush_tiny(self.current);
            }
        }
        self.current
    }
}

/// Crossfade between two read positions or discrete settings. A reversal
/// retraces the fade. A third destination waits for the current fade to
/// finish, then the latest request starts from a single audible endpoint.
/// Retargeting every sample therefore costs at most two reads per sample.
#[derive(Debug)]
pub struct Crossfade<T> {
    endpoints: Option<(T, T)>,
    mix: f64,
}

impl<T> Default for Crossfade<T> {
    fn default() -> Self {
        Self {
            endpoints: None,
            mix: 0.,
        }
    }
}

impl<T: PartialEq + Copy> Crossfade<T> {
    /// Blend complete stereo transfer functions evaluated on one input.
    #[inline]
    pub fn render(
        &mut self,
        requested: T,
        rate: f64,
        mut process: impl FnMut(T) -> [f64; 2],
    ) -> [f64; 2] {
        let (a, b, mix) = self.advance(requested, rate);
        let first = process(a);
        if a == b {
            first
        } else {
            crate::math::mix(first, process(b), mix)
        }
    }

    /// Preserve separate running histories through a change of algorithm.
    /// Use only with fixed-size storage whose clone cannot allocate.
    #[inline]
    pub fn render_with<S: Clone>(
        &mut self,
        requested: T,
        rate: f64,
        states: &mut [S; 2],
        process: impl FnMut(T, &mut S) -> [f64; 2],
    ) -> [f64; 2] {
        self.render_shaped(requested, rate, states, std::convert::identity, process)
    }

    /// A symmetric curve keeps both endpoints continuous when the fade reverses.
    /// Only the changed path evaluates the curve.
    #[inline]
    pub fn render_shaped<S: Clone>(
        &mut self,
        requested: T,
        rate: f64,
        states: &mut [S; 2],
        curve: impl FnOnce(f64) -> f64,
        mut process: impl FnMut(T, &mut S) -> [f64; 2],
    ) -> [f64; 2] {
        let (a, b, mix) = self.prepare(requested, rate, states);
        let first = process(a, &mut states[0]);
        if a == b {
            first
        } else {
            crate::math::mix(first, process(b, &mut states[1]), curve(mix))
        }
    }

    /// Fork a running filter at the start of a fade. If the second
    /// setting wins, promote its live state before processing this frame.
    #[inline]
    pub fn prepare<S: Clone>(
        &mut self,
        requested: T,
        rate: f64,
        states: &mut [S; 2],
    ) -> (T, T, f64) {
        let previous = self.endpoints;
        let (a, b, mix) = self.advance(requested, rate);
        if let Some((old, other)) = previous {
            // A slow network can complete a change in a single tick.
            // Only promote a second state if it actually ran.
            if a != old && old != other {
                // Only the winner runs now. The next fade will fork
                // from it again, so the old primary needs no backup.
                // A swap puts a whole filter bank on the audio stack.
                states[0] = states[1].clone();
            } else if a != b && b != other {
                states[1] = states[0].clone();
            }
        }
        (a, b, mix)
    }

    #[inline]
    /// Follow nearby edits directly when a single head is audible.
    /// A discontinuous jump (None) uses the ordinary two-head fade.
    pub fn glide(
        &mut self,
        requested: T,
        rate: f64,
        slide: impl FnOnce(T, T) -> Option<T>,
    ) -> (T, T, f64) {
        if let Some((a, b)) = self.endpoints
            && a == b
            && let Some(v) = slide(a, requested)
        {
            self.endpoints = Some((v, v));
            return (v, v, 0.);
        }
        self.advance(requested, rate)
    }

    #[inline]
    pub fn advance(&mut self, requested: T, rate: f64) -> (T, T, f64) {
        let (a, b) = self.endpoints.get_or_insert((requested, requested));
        if a == b {
            if requested == *a {
                return (*a, *a, 0.);
            }
            *b = requested;
        }
        let step = 500. / rate;
        self.mix += if requested == *a { -step } else { step };
        if self.mix <= 0. || self.mix >= 1. {
            if self.mix >= 1. {
                *a = *b;
            }
            *b = *a;
            self.mix = 0.;
        }
        (*a, *b, self.mix)
    }
}

/// A linear control ramp with an immediate first value. A new edit starts
/// from the last rendered value, even when it arrives mid-transition.
#[derive(Debug, Default)]
pub struct Control(Option<Smoother>);

impl Control {
    /// Last rendered value, or `None` before the first sample.
    pub fn current(&self) -> Option<f64> {
        self.0.as_ref().map(|ramp| ramp.current)
    }

    /// Smooth an automated coefficient over two milliseconds, independent
    /// of the host buffer size and the spacing between control events.
    #[inline]
    pub fn at_rate(&mut self, value: f64, rate: f64) -> f64 {
        self.follow(value, (rate * 0.002) as usize)
    }

    #[inline]
    pub fn follow(&mut self, value: f64, frames: usize) -> f64 {
        let smoother = self.0.get_or_insert(Smoother {
            current: value,
            target: value,
            ..Smoother::default()
        });
        smoother.set(value, frames);
        smoother.advance()
    }
}

/// Independent coefficient ramps. An edit to one knob must not restart
/// the other controls' transitions.
#[derive(Debug)]
pub struct Controls<const N: usize>([Control; N]);

impl<const N: usize> Default for Controls<N> {
    fn default() -> Self {
        Self(std::array::from_fn(|_| Control::default()))
    }
}

impl<const N: usize> Controls<N> {
    #[inline]
    pub fn follow(&mut self, targets: [f64; N], rate: f64) -> [f64; N] {
        std::array::from_fn(|i| self.0[i].at_rate(targets[i], rate))
    }
}

/// A second, short ramp limits the change of slope at a reversal.
/// Use on high-gain paths where an instantaneous change of slope can
/// itself create an audible edge. Both ramps settle within two ms.
#[derive(Debug)]
pub struct Gains<const N: usize> {
    first: [Smoother; N],
    second: [Smoother; N],
    initialized: bool,
}

impl<const N: usize> Default for Gains<N> {
    fn default() -> Self {
        Self {
            first: std::array::from_fn(|_| Smoother::default()),
            second: std::array::from_fn(|_| Smoother::default()),
            initialized: false,
        }
    }
}

impl<const N: usize> Gains<N> {
    #[inline]
    fn stages(&mut self, index: usize) -> (&mut Smoother, &mut Smoother) {
        (&mut self.first[index], &mut self.second[index])
    }

    /// Project both halves of a live ramp into the new working range.
    pub(crate) fn remap(&mut self, index: usize, change: impl Fn(f64) -> f64) {
        if self.initialized {
            for stage in [&mut self.first[index], &mut self.second[index]] {
                let next = change(stage.current);
                if next != stage.current {
                    stage.set(next, 0);
                }
            }
        }
    }

    #[inline]
    fn moving(&self, index: usize) -> bool {
        self.first[index].remaining != 0 || self.second[index].remaining != 0
    }

    #[inline]
    fn step(&mut self, index: usize, target: f64, frames: usize) -> f64 {
        let (a, b) = self.stages(index);
        a.set(target, frames);
        b.set(a.advance(), frames);
        b.advance()
    }

    /// Step both stages once per frame for a span with one target.
    /// An empty span does not initialize or retarget the bank.
    #[inline]
    pub fn block(&mut self, targets: [f64; N], rate: f64) -> impl FnMut() -> [f64; N] + '_ {
        let held = self.initialized
            && (0..N).all(|i| {
                !self.moving(i)
                    && self.first[i].target.to_bits() == targets[i].to_bits()
                    && self.second[i].current.to_bits() == targets[i].to_bits()
            });
        move || {
            if held {
                targets
            } else {
                self.follow(targets, rate)
            }
        }
    }

    #[inline]
    pub fn follow(&mut self, targets: [f64; N], rate: f64) -> [f64; N] {
        // The entire bank receives its first targets together. No
        // per-stage initialization checks are needed while it moves.
        if !self.initialized {
            for (i, &target) in targets.iter().enumerate() {
                self.first[i].set(target, 0);
                self.second[i].set(target, 0);
            }
            self.initialized = true;
            return targets;
        }
        let frames = (rate * 0.001) as usize;
        std::array::from_fn(|i| self.step(i, targets[i], frames))
    }
}

/// Fade an entire stage at its bypass boundary. During the outgoing
/// transition keep the last audible coefficients, even if the knob
/// has moved past the filter's working range.
#[derive(Debug, Default)]
pub struct Switched<const N: usize> {
    controls: Controls<N>,
    fade: Switch,
}

impl<const N: usize> Switched<N> {
    pub fn audible(&self) -> bool {
        self.fade.0.is_some_and(|level| level > 0.)
    }

    #[inline]
    pub fn advance(&mut self, target: Option<[f64; N]>, rate: f64) -> Option<([f64; N], f64)> {
        self.weighted(target, f64::from(target.is_some()), rate)
    }

    /// Blend in a whole filter near its open endpoint. For an edit
    /// toward bypass, scale the requested cutoff movement by how much
    /// of the path will remain. The old cutoff holds at exact bypass,
    /// and the next representable setting keeps the same outgoing tail.
    #[inline]
    pub fn engage(&mut self, target: [f64; N], mix: f64, rate: f64) -> Option<([f64; N], f64)> {
        let prior = self.fade.0.unwrap_or(0.);
        let controls = if mix == 0. {
            None
        } else if mix < prior {
            Some(std::array::from_fn(|i| {
                let x = self.controls.0[i].current().unwrap_or(target[i]);
                x + (target[i] - x) * (mix / prior)
            }))
        } else {
            Some(target)
        };
        self.weighted(controls, mix, rate)
    }

    #[inline]
    pub(crate) fn weighted(
        &mut self,
        target: Option<[f64; N]>,
        mix: f64,
        rate: f64,
    ) -> Option<([f64; N], f64)> {
        let active = self.audible();
        let wet = self.fade.toward(mix, rate);
        if wet == 0. {
            if active {
                self.controls = Controls::default();
            }
            return None;
        }
        let values = if let Some(values) = target {
            self.controls.follow(values, rate)
        } else {
            std::array::from_fn(|i| self.controls.0[i].current().unwrap_or_default())
        };
        Some((values, wet))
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
    use super::{Chase, Smoother, Span, Targets, frames, mono_frames};

    #[test]
    fn a_one_tick_switch_never_promotes_a_dormant_filter() {
        let mut fade = super::Crossfade::default();
        let mut states = [0., -1000.];
        let mut render = |choice: i32, rate| {
            fade.render_with(choice, rate, &mut states, |gain, value| {
                *value += f64::from(gain);
                [*value; 2]
            })[0]
        };
        for _ in 0..2 {
            for _ in 0..4 {
                render(1, 250.);
            }
        }
        assert_eq!(render(3, 250.), 11.);
        // Both histories run at the next edit. A third request at the
        // endpoint promotes the audible state, then inherits it directly.
        assert_eq!(render(4, 1000.), 14.5);
        assert_eq!(render(6, 1000.), 19.);
        assert_eq!(render(6, 500.), 25.);
        assert_eq!(render(1, 250.), 26.);
    }

    #[test]
    fn a_finished_fade_never_reads_the_retired_bank() {
        // All nine-edit sequences of three choices, including reversals
        // and requests for a third setting while both paths are live.
        for mut sequence in 0..3_u32.pow(9) {
            let mut fade = super::Crossfade::default();
            let mut states = [0_u32, u32::MAX];
            for _ in 0..9 {
                let choice = sequence % 3;
                sequence /= 3;
                let previous = fade.endpoints;
                let before = states;
                let (a, b, _) = fade.prepare(choice, 1500., &mut states);
                if let Some((x, y)) = previous {
                    // A continuing path keeps its own history. A newly
                    // opened path inherits the current primary history.
                    assert_eq!(states[0], before[usize::from(a != x && a == y)]);
                    if a != b {
                        assert_eq!(states[1], before[usize::from(b == y)]);
                    }
                }
                // Append the processed choice to each path's history
                // and poison any dormant copy before the next edit.
                states[0] = 4 * states[0] + a + 1;
                states[1] = if a == b {
                    u32::MAX
                } else {
                    4 * states[1] + b + 1
                };
            }
        }
    }

    #[test]
    fn switching_reads_reverse_and_finish_under_dense_automation() {
        let mut fade = super::Crossfade::default();
        assert_eq!(fade.advance(0, 32000.), (0, 0, 0.));
        assert_eq!(fade.advance(1, 32000.), (0, 1, 1. / 64.));
        assert_eq!(fade.advance(0, 32000.), (0, 0, 0.));
        for target in 1..=64 {
            let (a, b, mix) = fade.advance(target, 32000.);
            assert_eq!(
                f64::from(a) + f64::from(b - a) * mix,
                f64::from(target) / 64.
            );
        }
        for _ in 0..64 {
            fade.advance(47, 32000.);
        }
        assert_eq!(fade.advance(47, 32000.), (47, 47, 0.));
    }

    #[test]
    fn a_later_edit_does_not_accelerate_an_earlier_ramp() {
        let mut targets = Targets::default();
        let _ = targets.update([0., 1.]);
        let mut values = Vec::new();
        for (frames, tail, target) in [(3, 5, [1., 1.]), (2, 3, [1., 0.]), (3, 0, [1., 1.])] {
            let span = Span::new(tail, frames);
            let block = targets.update_in(span, target);
            for (_, r) in span.mono_frames(&mut vec![0.; frames]) {
                values.push(block.at_or_hold(r));
            }
        }
        assert_eq!(values.len(), 8);
        for (i, [a, b]) in values.iter().copied().enumerate() {
            assert_eq!(a, (i + 1) as f64 / 8.);
            assert!((b - [1., 1., 1., 0.8, 0.6, 11. / 15., 13. / 15., 1.][i]).abs() < 1e-12);
        }
    }

    #[test]
    fn chase_keeps_the_speed_of_the_last_actual_move() {
        let mut control = Chase::default();
        control.set(1.);
        assert_eq!(control.advance(), 1.);
        control.set(0.);
        let first = 150. / 151.;
        assert_eq!(control.advance(), first);
        control.set(0.);
        assert_eq!(control.advance(), (first * 150.) / 151.);
        for _ in 0..10_000 {
            control.advance();
        }
        assert_eq!(control.advance(), 0.);
        control.set(0.5);
        assert_eq!(control.advance(), 0.5 / 201.);
    }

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
    fn an_unchanged_clock_stays_exact_while_the_mix_moves() {
        let mut targets = Targets::default();
        let step = 1.0 / 9.0;
        assert_eq!(
            targets.update([step, 0.]).stationary(),
            [Some(step), Some(0.)]
        );
        let block = targets.update([step, 1.]);
        assert_eq!(block.stationary(), [Some(step), None]);
        for (_, frame) in mono_frames(&mut [0.; 28]) {
            let [clock, mix] = block.at_or_hold(frame);
            assert_eq!(clock, step);
            assert_eq!(mix, frame.between(0., 1.));
        }
    }

    #[test]
    fn held_gains_keep_each_stage_and_signed_zero_across_edits() {
        let mut blocked = super::Gains::<4>::default();
        let mut scalar = super::Gains::<4>::default();
        for rate in [44100., 96000., 192000., 47952.048] {
            for (n, targets) in [
                (0, [0.5; 4]),
                (7, [1., -0., 0., 1.]),
                (1, [0., 0., 1., -1.]),
                (31, [0.5, 0., 1., 1.]),
                (0, [0.; 4]),
                (47, [0.5, 0., 1., 1.]),
                (513, [-0., 1., 0., 0.5]),
                (512, [-0., 1., 0., 0.5]),
                (9, [0., 1., -0., 0.5]),
            ] {
                let mut next = blocked.block(targets, rate);
                for _ in 0..n {
                    assert_eq!(
                        next().map(f64::to_bits),
                        scalar.follow(targets, rate).map(f64::to_bits)
                    );
                }
            }
        }
    }

    #[test]
    fn cascaded_gain_ramps_load_immediately_and_settle_within_two_ms() {
        let mut gains = super::Gains::default();
        for rate in [44100., 48000., 192000.] {
            assert_eq!(gains.follow([1., 0.], rate), [1., 0.]);
            let frames = (rate * 0.001) as usize;
            let first = gains.follow([1., 20.], rate);
            assert_eq!(first[0], 1.);
            assert!((first[1] - 20. / (frames * frames) as f64).abs() < 1e-14);
            for _ in 0..frames * 2 {
                gains.follow([1., 20.], rate);
            }
            assert_eq!(gains.follow([1., 20.], rate), [1., 20.]);
            gains = super::Gains::default();
        }
    }

    #[test]
    fn control_chase_keeps_time_when_the_rate_changes_between_edits() {
        let mut chase = Chase::default();
        chase.set_at(0., 44100.);
        chase.set_at(1., 44100.);
        for (rate, frames, total) in [
            (44100., 441, 441),
            (192000., 1920, 882),
            (48000., 480, 1323),
        ] {
            chase.set_at(1., rate);
            for _ in 0..frames {
                chase.advance();
            }
            let expected = 1. - (150_f64 / 151.).powi(total);
            assert!((chase.current - expected).abs() < 1e-13);
        }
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
