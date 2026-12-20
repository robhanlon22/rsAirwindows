//! Opt-in interpolation before the original continuous control curves.
//! Only a transition needs one-frame calls. Static presets keep the usual
//! block loop and have no startup transition or signal delay.
use super::Gains;
use crate::{Kernel, MonoKernel, Precision};
use std::ops::Range;

/// One constant control array and the audio for which it applies.
pub type Segment<'a, const N: usize> = (&'a [f32; N], &'a mut [f64], &'a mut [f64]);

/// A native effect whose timing setup is shared across an automation curve.
/// Keep per-frame state and parameter-dependent calculations inside the loop.
/// Independent block ramps must stay outside the adapter.
pub trait Segments<const N: usize>: Default + Send {
    /// Allocate the fixed storage required at activation.
    fn prepared(_c: crate::Preparation) -> Self {
        Self::default()
    }
    /// Preserve any buffers allocated during preparation.
    fn reset(&mut self) {
        *self = Self::default();
    }

    /// Opt out on clocks where sharing work costs more than it saves.
    fn accepts_curve(_rate: f64) -> bool {
        true
    }

    /// Process one held block or a sequence of single-frame edits.
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = Segment<'a, N>>,
    );
}

/// Adapt [Segments] for [Continuous] without storing a second set of controls.
#[derive(Debug, Default)]
pub struct Batched<T>(T);

impl<T: Segments<N>, const N: usize> Kernel<N> for Batched<T> {
    fn prepared(c: crate::Preparation) -> Self {
        Self(T::prepared(c))
    }
    fn reset(&mut self) {
        self.0.reset();
    }

    fn accepts_curve(rate: f64) -> bool {
        T::accepts_curve(rate)
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0
            .process(precision, rate, std::iter::once((params, left, right)));
    }

    #[inline(never)]
    fn render_curve(
        &mut self,
        precision: Precision,
        rate: f64,
        curve: &[[f32; N]],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let edits = curve
            .iter()
            .zip(left.iter_mut().map(std::slice::from_mut))
            .zip(right.iter_mut().map(std::slice::from_mut))
            .map(|((p, l), r)| (p, l, r));
        self.0.process(precision, rate, edits);
    }
}

/// A set bit selects a normalized control in parameter order. Omit the
/// mask when every parameter is continuous. Leave setup controls, mode
/// selectors, delay addresses and internal ramps out of the selection.
#[derive(Debug, Default)]
pub struct Continuous<T, const N: usize, const MASK: u64 = { u64::MAX }, R = ()> {
    kernel: T,
    motion: Motion<N, R>,
}

#[derive(Debug, Default)]
struct Motion<const N: usize, R = ()> {
    rule: R,
    target: Option<[f32; N]>,
    gains: Gains<N>,
    moving: u64,
    tail: usize,
}

/// Optional state adjustment on a discrete edit. The ordinary ramp
/// uses the zero-sized default rule and never scans the audio.
pub(crate) trait Retarget<const N: usize>: Default + Send {
    /// Extra discrete controls that can change how state is transferred.
    /// These are observed at an edit but never interpolated.
    const WATCH: u64 = 0;

    const DURATION_SCALE: f64 = 1.;
    fn observe(&mut self, _left: &[f64], _right: &[f64]) {}
    fn retarget(&mut self, _gains: &mut Gains<N>, _old: &[f32; N], _new: &[f32; N]) {}
}
impl<const N: usize> Retarget<N> for () {}

/// A brief move off a settled setting can run an entire detector cycle
/// before the ordinary two ramps return. Retrace just the first reversal
/// at the outgoing slew or slower. A continuing LFO still gets the full
/// smoothing window so either starting polarity converges to the same mean.
/// MICROS is the duration of each of the two ramps in microseconds.
#[derive(Debug, Default)]
pub struct Reversible<const BITS: u64, const MICROS: u16 = 1000> {
    armed: u64,
}

impl<const N: usize, const BITS: u64, const MICROS: u16> Retarget<N> for Reversible<BITS, MICROS> {
    const DURATION_SCALE: f64 = MICROS as f64 / 1000.;
    fn retarget(&mut self, gains: &mut Gains<N>, old: &[f32; N], new: &[f32; N]) {
        for i in 0..N {
            if old[i] != new[i] {
                self.edit(gains, i, f64::from(new[i]));
            }
        }
    }
}

impl<const BITS: u64, const MICROS: u16> Reversible<BITS, MICROS> {
    fn edit<const N: usize>(&mut self, gains: &mut Gains<N>, index: usize, target: f64) {
        let bit = 1 << index;
        if bit & BITS == 0 {
            return;
        }
        if !gains.moving(index) {
            self.armed |= bit;
        } else if self.armed & bit != 0 {
            self.armed &= !bit;
            gains.retrace(index, target);
        }
    }
}

/// Physical gains derived from a selector or a nonlinear combination
/// of controls. Retrace each moving gain independently so a brief edit
/// on one band cannot hurry another band's pending transition.
#[derive(Debug, Default)]
pub struct Levels<const N: usize> {
    motion: Reversible<{ u64::MAX }>,
    gains: Gains<N>,
}

impl<const N: usize> Levels<N> {
    #[inline]
    pub fn follow(&mut self, targets: [f64; N], rate: f64) -> [f64; N] {
        const { assert!(N > 0 && N <= 64) }
        for (index, &target) in targets.iter().enumerate() {
            if let Some(ref old) = self.gains.first.0[index].0
                && old.target != target
            {
                self.motion.edit(&mut self.gains, index, target);
            }
        }
        self.gains.follow(targets, rate)
    }
}

/// A single physical gain. See [Levels].
#[derive(Debug, Default)]
pub struct Level(Levels<1>);

impl Level {
    #[inline]
    pub fn follow(&mut self, target: f64, rate: f64) -> f64 {
        self.0.follow([target], rate)[0]
    }
}

/// A first attack after silence should use the selected detector window,
/// clamp or wet level. Project only these controls, and taper the treatment
/// away continuously by -90 dBFS. On live input keep the ordinary glide.
#[derive(Debug, Default)]
pub struct AfterQuiet<
    const BITS: u64,
    const REVERSIBLE: u64 = 0,
    const BYPASS_AT_ONE: bool = false,
    const FLOOR_CODES: u16 = 0,
> {
    recent: [f64; 2],
    previous: f64,
    first: f64,
    motion: Reversible<REVERSIBLE>,
}

impl<
    const N: usize,
    const BITS: u64,
    const REVERSIBLE: u64,
    const BYPASS_AT_ONE: bool,
    const FLOOR_CODES: u16,
> Retarget<N> for AfterQuiet<BITS, REVERSIBLE, BYPASS_AT_ONE, FLOOR_CODES>
{
    fn observe(&mut self, left: &[f64], right: &[f64]) {
        // Two earlier frames distinguish silence from a zero crossing.
        // Only bypass-at-one also needs the first incoming frame.
        // In either case the new callback's length has no influence.
        self.previous = crate::math::peak(self.recent);
        if BYPASS_AT_ONE && !left.is_empty() {
            self.first = crate::math::peak([left[0], right[0]]);
        }
        let count = left.len().min(2);
        self.recent.copy_within(count.., 0);
        for i in 0..count {
            let j = left.len() - count + i;
            self.recent[2 - count + i] = crate::math::peak([left[j], right[j]]);
        }
    }

    fn retarget(&mut self, gains: &mut Gains<N>, old: &[f32; N], new: &[f32; N]) {
        self.motion.retarget(gains, old, new);
        for i in 0..N {
            if (1 << i) & BITS == 0 || old[i] == new[i] {
                continue;
            }
            let target = f64::from(new[i]);
            let floor = f64::from(FLOOR_CODES);
            let mut live = crate::math::smoothstep((self.previous * 32768. - floor) / (floor + 1.));
            // A compressor disabled as its input stops must start aging
            // on the first quiet tick. Only project toward bypass near
            // the top of the threshold range.
            if BYPASS_AT_ONE {
                let bypass = crate::math::smoothstep(1. - (1. - target) * 127.);
                let active = crate::math::smoothstep(self.first * 32768.);
                live *= 1. - (1. - active) * bypass;
            }
            if live < 1. {
                gains.remap(i, |value| target + (value - target) * live);
            }
        }
    }
}

impl<const N: usize> Gains<N> {
    fn retrace(&mut self, index: usize, target: f64) {
        let (Some(first), Some(second)) = (&mut self.first.0[index].0, &mut self.second.0[index].0)
        else {
            return;
        };
        if first.remaining == 0
            || second.remaining == 0
            || (first.current - target) * first.step <= 0.
            || (second.current - target) * second.step <= 0.
        {
            return;
        }
        // The visible ramp returns directly. Never restart an excursion
        // by feeding it the hidden ramp's old, more distant endpoint.
        let a = (first.current - target) / first.step;
        let b = (second.current - target) / second.step;
        let frames = (a.max(b).ceil() as usize).saturating_add(1);
        if frames < second.remaining {
            first.set(target, 0);
            second.set(target, frames);
        }
    }
}

impl<const N: usize, R: Retarget<N>> Motion<N, R> {
    #[inline]
    #[cfg(test)]
    fn render<const MASK: u64>(
        &mut self,
        params: &[f32; N],
        rate: f64,
        len: usize,
        mut process: impl FnMut(&[f32; N], Range<usize>, usize),
    ) {
        self.walk::<MASK>(params, rate, len, false, |run, range, tail| {
            process(&run[0], range, tail);
        });
    }

    // If every moving first stage is still on the straight part of
    // its ramp, every sample gives the second stage a new target. Put
    // independent controls side by side so the compiler can evaluate
    // those recurrences in parallel. The last tick still snaps to the
    // target in the ordinary scalar path below.
    fn glide(
        &mut self,
        params: &[f32; N],
        held: &[f32; N],
        frames: usize,
        curve: &mut [[f32; N]],
    ) -> bool {
        let mut first = [0.; N];
        let mut second = [0.; N];
        let mut step = [0.; N];
        let mut slope = [0.; N];
        for j in 0..N {
            if self.moving & (1 << j) == 0 {
                if held[j].to_bits() == (-0.0_f32).to_bits() {
                    return false;
                }
                first[j] = f64::from(held[j]);
                second[j] = first[j];
                continue;
            }
            let (a, b) = self.gains.stages(j);
            a.set(f64::from(params[j]), frames);
            // Normalized controls stay in [0,1]. A smaller step can
            // round back to the prior target, which must not retrigger.
            if a.remaining <= curve.len() || a.step.abs() < f64::EPSILON || a.current != b.target {
                return false;
            }
            first[j] = a.current;
            second[j] = b.current;
            step[j] = a.step;
        }
        for point in &mut *curve {
            for j in 0..N {
                first[j] += step[j];
                slope[j] = (first[j] - second[j]) / frames as f64;
                second[j] += slope[j];
                point[j] = second[j] as f32;
            }
        }
        for j in 0..N {
            if self.moving & (1 << j) == 0 {
                continue;
            }
            let (a, b) = self.gains.stages(j);
            a.current = first[j];
            a.remaining -= curve.len();
            b.target = first[j];
            b.current = second[j];
            b.step = slope[j];
            b.remaining = frames - 1;
        }
        true
    }

    #[inline]
    fn walk<const MASK: u64>(
        &mut self,
        params: &[f32; N],
        rate: f64,
        len: usize,
        batch: bool,
        mut process: impl FnMut(&[[f32; N]], Range<usize>, usize),
    ) {
        const {
            assert!(
                N > 0
                    && N <= 64
                    && MASK != 0
                    && (MASK == u64::MAX || MASK.leading_zeros() as usize >= 64 - N)
            );
        }
        let rate = rate * R::DURATION_SCALE;
        let tail = std::mem::take(&mut self.tail);
        if let Some(old) = self.target {
            let mut changed = 0;
            for i in 0..N {
                let bit = 1 << i;
                if (MASK | R::WATCH) & bit != 0 && params[i] != old[i] {
                    changed |= bit;
                }
            }
            if changed != 0 {
                self.rule.retarget(&mut self.gains, &old, params);
                // Discrete selectors can project other controls. Otherwise
                // keep advancing only the changed or already moving ones.
                self.moving |= if changed & R::WATCH != 0 {
                    MASK & (u64::MAX >> (64 - N))
                } else {
                    changed & MASK
                };
                self.target = Some(*params);
            }
        } else {
            self.gains.follow(params.map(f64::from), rate);
            self.target = Some(*params);
        }
        let frames = (rate * 0.001) as usize;
        let mut p = *params;
        let mut i = 0;
        let advance = |this: &mut Self, p: &mut [f32; N]| {
            let mut pending = this.moving;
            while pending != 0 {
                let j = pending.trailing_zeros() as usize;
                pending &= pending - 1;
                p[j] = this.gains.step(j, f64::from(params[j]), frames) as f32;
                if !this.gains.moving(j) {
                    this.moving &= !(1 << j);
                }
            }
        };
        // Native kernels can also use the parallel ramp on dense edits.
        // Only opt-in kernels receive a curve. Preserve the single-frame
        // callbacks and their block tails for every other kernel.
        let dense = N >= 2 && len >= 8 && self.moving.count_ones() as usize * 2 >= N;
        if (batch || dense) && len > 1 && self.moving != 0 {
            let mut curve = [[0.; N]; 32];
            while self.moving != 0 && i < len {
                let first = i;
                let n = curve.len().min(len - first);
                if dense
                    && frames > 1
                    && n >= 8
                    && self.moving.count_ones() as usize * 2 >= N
                    && self.glide(params, &p, frames, &mut curve[..n])
                {
                    i += n;
                } else {
                    while i - first < 32 && self.moving != 0 && i < len {
                        advance(self, &mut p);
                        curve[i - first] = p;
                        i += 1;
                    }
                }
                if batch {
                    process(&curve[..i - first], first..i, tail.saturating_add(len - i));
                } else {
                    for (index, point) in (first..i).zip(&curve) {
                        process(
                            std::slice::from_ref(point),
                            index..index + 1,
                            tail.saturating_add(len - index - 1),
                        );
                    }
                }
            }
        } else {
            while self.moving != 0 && i < len {
                advance(self, &mut p);
                process(
                    std::slice::from_ref(&p),
                    i..i + 1,
                    tail.saturating_add(len - i - 1),
                );
                i += 1;
            }
        }
        if i < len {
            process(std::slice::from_ref(params), i..len, tail);
        }
    }
}

impl<T: Kernel<N>, const N: usize, const MASK: u64, R: Retarget<N>> Kernel<N>
    for Continuous<T, N, MASK, R>
{
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            kernel: T::prepared(c),
            motion: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.motion = Motion::default();
        self.kernel.reset();
    }
    fn set_block_tail(&mut self, frames: usize) {
        self.motion.tail = frames;
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.motion.rule.observe(left, right);
        self.motion.walk::<MASK>(
            params,
            rate,
            left.len(),
            T::accepts_curve(rate),
            |curve, range, tail| {
                if curve.len() > 1 {
                    return self.kernel.render_curve(
                        precision,
                        rate,
                        curve,
                        &mut left[range.clone()],
                        &mut right[range],
                    );
                }
                let values = &curve[0];
                self.kernel.set_block_tail(tail);
                self.kernel.render(
                    precision,
                    rate,
                    values,
                    &mut left[range.clone()],
                    &mut right[range],
                );
            },
        );
    }
}

impl<T: MonoKernel<N>, const N: usize, const MASK: u64, R: Retarget<N>> MonoKernel<N>
    for Continuous<T, N, MASK, R>
{
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            kernel: T::prepared(c),
            motion: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.motion = Motion::default();
        self.kernel.reset();
    }
    fn set_block_tail(&mut self, frames: usize) {
        self.motion.tail = frames;
    }
    fn render_mono(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        samples: &mut [f64],
    ) {
        self.motion.rule.observe(samples, samples);
        self.motion.walk::<MASK>(
            params,
            rate,
            samples.len(),
            T::accepts_curve(rate),
            |curve, range, tail| {
                if curve.len() > 1 {
                    return self.kernel.render_curve(rate, curve, &mut samples[range]);
                }
                let values = &curve[0];
                self.kernel.set_block_tail(tail);
                self.kernel
                    .render_mono(precision, rate, values, &mut samples[range]);
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Continuous, Motion, Reversible};

    #[test]
    fn a_control_that_settles_inside_a_curve_keeps_its_signed_zero() {
        for batch in [false, true] {
            let mut motion = Motion::<2>::default();
            motion.render::<3>(&[1., 0.], 96000., 1, |_, _, _| {});
            motion.render::<3>(&[-0., 0.], 96000., 168, |_, _, _| {});
            motion.walk::<3>(&[0., 1.], 96000., 64, batch, |curve, range, _| {
                for (i, p) in curve.iter().enumerate() {
                    if range.start + i >= 32 {
                        assert_eq!(p[0].to_bits(), (-0.0_f32).to_bits());
                    }
                }
            });
        }
    }

    #[test]
    fn dense_native_glides_preserve_scalar_samples_and_tails() {
        fn compare<const N: usize>() {
            let mut scalar = Motion::<N>::default();
            let mut native = Motion::<N>::default();
            for (edit, len) in [2, 32, 1, 49, 96, 13, 512, 4, 64].into_iter().enumerate() {
                let rate = [44100., 48000., 96000.][edit % 3];
                let params = std::array::from_fn(|j| ((edit * 3 + j * 5) % 19) as f32 / 18.);
                let mut expected = Vec::new();
                for _ in 0..len {
                    scalar.render::<{ u64::MAX }>(&params, rate, 1, |p, _, _| {
                        expected.push(p.map(f32::to_bits));
                    });
                }
                native.tail = 17;
                let mut actual = Vec::new();
                native.walk::<{ u64::MAX }>(&params, rate, len, false, |p, range, tail| {
                    assert_eq!(p.len(), 1);
                    assert_eq!(tail, 17 + len - range.end);
                    actual.extend(range.map(|_| p[0].map(f32::to_bits)));
                });
                assert_eq!(actual, expected);
            }
        }
        compare::<2>();
        compare::<3>();
        compare::<7>();
        compare::<37>();
    }

    #[test]
    fn curve_batches_preserve_edits_reversals_and_exact_resting_frames() {
        const MASK: u64 = (1 << 37) - 2;
        let render = |batch| {
            let mut m = Motion::<37, Reversible<MASK>>::default();
            let mut out = Vec::new();
            for (i, len) in [1, 33, 13, 32, 49, 2, 1, 5, 193, 17, 512]
                .into_iter()
                .enumerate()
            {
                let p = std::array::from_fn(|j| ((i + j) % (j % 7 + 2)) as f32 * 0.125);
                m.tail = 43;
                m.walk::<MASK>(&p, 48000., len, batch, |curve, range, tail| {
                    assert_eq!(tail, 43 + len - range.end);
                    if curve.len() == 1 {
                        out.extend(range.map(|_| curve[0].map(f32::to_bits)));
                    } else {
                        assert_eq!(curve.len(), range.len());
                        out.extend(curve.iter().map(|p| p.map(f32::to_bits)));
                    }
                });
            }
            out
        };
        assert_eq!(render(true), render(false));
    }

    #[test]
    fn dense_moves_rejoin_scalar_updates_at_the_same_sample() {
        const MASK: u64 = (1 << 12) - 2;
        let render = |batch| {
            let mut m = Motion::<12, Reversible<MASK>>::default();
            let mut p = [0.; 12];
            let mut out = Vec::new();
            for i in 0..64 {
                let len = [1, 32, 9, 2, 65, 114, 8, 27][i % 8];
                let rate = [44100., 48000., 96000., 47952.048][i / 16];
                p[0] = if i % 11 == 5 { -0.0 } else { 0. };
                for (j, target) in p.iter_mut().enumerate().skip(1) {
                    if i % 5 == 3 && j % 2 == 0 {
                        continue;
                    }
                    *target = match (i % 16, j) {
                        (0, _) => 0.,
                        (1, _) => 1.,
                        (6, 4) => f32::MIN_POSITIVE,
                        (7, 4) => f32::EPSILON,
                        _ => ((i * 3 + j * 7) % 19) as f32 / 18.,
                    };
                }
                m.walk::<MASK>(&p, rate, len, batch, |curve, range, _| {
                    for k in 0..range.len() {
                        out.push(curve[k.min(curve.len() - 1)].map(f32::to_bits));
                    }
                });
            }
            out
        };
        assert_eq!(render(true), render(false));
    }

    #[test]
    fn a_short_return_does_not_bias_alternating_automation() {
        for rate in [44100., 48000., 96000., 192000.] {
            for start in [0_f32, 1.] {
                let mut motion = Motion::<1, Reversible<1>>::default();
                let mut step = |value| {
                    let mut level = 0.;
                    motion.render::<1>(&[value], rate, 1, |[x], _, _| level = *x);
                    level
                };
                assert_eq!(step(start), start);
                let peak = step(1. - start);
                let next = step(start);
                assert!((next - start).abs() <= (peak - start).abs());
                for _ in 0..3 {
                    step(start);
                }
                assert_eq!(step(start), start);
                for _ in 0..((rate * 0.006) as usize) {
                    step(1. - start);
                    step(start);
                }
                assert!((step(1. - start) - 0.5).abs() < 0.001);
            }
        }
    }
    use crate::{MonoKernel, Precision};

    #[test]
    fn a_setting_loads_at_once_and_only_selected_controls_move() {
        let mut m = Motion::<3>::default();
        let first = [0.25, 1., 0.5];
        m.render::<5>(&first, 48000., 256, |p, r, tail| {
            assert_eq!(*p, first);
            assert_eq!((r, tail), (0..256, 0));
        });
        let mut previous = first;
        for i in 0..96 {
            let mode = (i % 2) as f32;
            m.render::<5>(&[1., mode, 0.], 48000., 1, |p, _, _| {
                assert_eq!(p[1], mode);
                assert!(p[0] >= previous[0] && p[2] <= previous[2]);
                if i == 0 {
                    assert!((p[0] - 0.25 - 0.75 / (48. * 48.)).abs() < 1e-7);
                }
                previous = *p;
            });
        }
        assert_eq!(previous, [1., 1., 0.]);
        assert_eq!(m.moving, 0);
    }

    #[test]
    fn a_selector_can_restart_a_settled_control_while_another_keeps_moving() {
        #[derive(Default)]
        struct Mode;
        impl super::Retarget<64> for Mode {
            const WATCH: u64 = 1;
            fn retarget(&mut self, gains: &mut super::Gains<64>, old: &[f32; 64], new: &[f32; 64]) {
                if old[0] != new[0] {
                    gains.remap(63, |_| 1.);
                }
            }
        }

        const MASK: u64 = 1 << 63 | 2;
        let mut m = Motion::<64, Mode>::default();
        let mut p = [0.; 64];
        m.render::<MASK>(&p, 48000., 1, |_, _, _| {});
        p[1] = 1.;
        m.render::<MASK>(&p, 48000., 32, |_, _, _| {});
        p[0] = 1.;
        m.render::<MASK>(&p, 48000., 1, |x, _, _| {
            assert_eq!(x[0], 1.);
            assert!(x[1] > 0.1 && x[1] < 1.);
            assert!(x[63] > 0.99);
        });
        m.render::<MASK>(&p, 48000., 100, |x, range, _| {
            if range.end == 100 {
                assert_eq!(*x, p);
            }
        });
        assert_eq!(m.moving, 0);
    }

    #[test]
    fn reversals_and_rate_changes_do_not_depend_on_buffer_splits() {
        let render = |stride: usize| {
            let mut m = Motion::<1>::default();
            let mut out = Vec::new();
            for (x, rate, len) in [(0., 44100., 1), (1., 44100., 32), (0., 192000., 512)] {
                for i in (0..len).step_by(stride) {
                    let n = stride.min(len - i);
                    m.tail = len - i - n;
                    m.render::<1>(&[x], rate, n, |p, r, tail| {
                        assert_eq!(tail, len - i - r.end);
                        out.extend(r.map(|_| p[0]));
                    });
                }
            }
            out
        };
        let samples = render(512);
        assert_eq!(samples, render(1));
        assert_eq!(samples, render(17));
        assert!(samples[32] > 0.1);
        assert!((samples[32] - samples[33]).abs() < 0.004);
        assert_eq!(samples[32 + 384], 0.);
    }

    #[derive(Default)]
    struct Readback;

    impl MonoKernel<1> for Readback {
        fn render_mono(&mut self, _: Precision, _: f64, p: &[f32; 1], samples: &mut [f64]) {
            samples.fill(f64::from(p[0]));
        }
    }

    #[test]
    fn reset_clears_an_in_flight_mono_edit() {
        let mut effect = Continuous::<Readback, 1>::default();
        let mut x = [0.; 8];
        for value in [1., 0.] {
            effect.render_mono(Precision::Double, 44100., &[value], &mut x);
        }
        assert!(x[0] > x[7] && x[7] > 0.);
        effect.reset();
        effect.render_mono(Precision::Double, 44100., &[0.25], &mut x);
        assert_eq!(x, [0.25; 8]);
    }
}
