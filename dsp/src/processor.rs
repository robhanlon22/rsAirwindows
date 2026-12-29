//! Host-independent lifecycle and in-place block processing.

/// A host activation fixes the sample rate until deactivation. The direct
/// constructor uses the default when no rate was specified.
#[derive(Clone, Copy, Debug, Default)]
pub struct Preparation(pub(crate) f64);

impl Preparation {
    pub(crate) fn new(rate: f64) -> Self {
        if (44_100.0..=192_000.0).contains(&rate) {
            Self(clock_rate(rate))
        } else {
            Self::default()
        }
    }

    /// Exact host rate in Hz, or `None` for an unspecified rate.
    pub fn rate(self) -> Option<f64> {
        (self.0 != 0.).then_some(self.0)
    }
}

/// A stateful processor that replaces both channels of a stereo block in place.
///
/// Pass equal-length slices and a sample rate in Hz from 44,100 through 192,000.
/// Mono effects keep independent histories for the two channels.
///
/// Supply one normalized value per control in [`crate::Metadata::params`] order.
/// Values outside `0.0..=1.0` are clamped. To change a control partway through
/// a block, split both channels at that frame and process each part in turn.
/// To preserve within-block lookahead across these splits, call
/// [`Effect::scan_block`] before processing the first part.
///
/// Empty or mismatched buffers, an invalid rate, a wrong control count or a
/// nonfinite control value leave the buffers and processor state unchanged.
/// Valid blocks replace subnormal inputs at the selected host precision
/// and any sample that converts to a nonfinite `f32` with silence.
/// Effects with single-precision feedback may also reject magnitudes
/// above `f32::MAX / 65536` to leave room for intermediate sums.
pub trait Effect: Send {
    /// Before automation or scratch capacity splits a callback, offer its
    /// entire sanitized input once at the host precision. Render all parts
    /// in order. Only processors with within-block lookahead consume it.
    fn scan_block(&mut self, _input: &mut dyn ExactSizeIterator<Item = [f64; 2]>) {}

    /// Before rendering a partial block, supply the number of samples that
    /// follow this segment in the same host callback. Block ramps use this
    /// to retain their time base across unrelated automation boundaries.
    fn set_block_tail(&mut self, _frames: usize) {}

    /// Clear all histories in place, retaining the allocated delay storage.
    fn reset(&mut self);
    /// Render a stereo block in place using the double-precision signal path.
    fn process(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]);
    /// Render in place with single-precision input and output rounding.
    ///
    /// Supply `f64` buffers as for [`Self::process`]. Samples are rounded to
    /// `f32` on the way in and out of the processor. If an output
    /// cannot be represented as a finite `f32`, that sample becomes zero.
    fn process_f32(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]);

    /// Native float adapters already classify and widen input and will
    /// round and check output when writing the host buffers. Their scratch
    /// buffers contain only widened normal floats and zeros on entry.
    #[doc(hidden)]
    fn process_widened_f32(
        &mut self,
        rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process_f32(rate, params, left, right);
    }
}

/// Both paths use double-precision scratch buffers. The selected host format
/// determines input rounding, dither and a few processor-specific coefficients.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Precision {
    /// Round input and output samples to `f32`.
    Single,
    /// Use `f64` input and output samples.
    Double,
}

impl Precision {
    /// Keep finite, normal double inputs that round to a finite float.
    /// Shared with native adapters that also capture a dry signal.
    #[doc(hidden)]
    #[inline]
    pub fn double_input(x: f64) -> f64 {
        // The first value to overflow to infinity is halfway between
        // f32::MAX and the next power of two. Comparing magnitudes by
        // their bits also rejects all subnormal and nonfinite inputs.
        const LAST: f64 = f32::MAX as f64;
        const LIMIT: f64 = LAST + (LAST - f32::MAX.next_down() as f64) * 0.5;
        if (f64::MIN_POSITIVE.to_bits()..LIMIT.to_bits()).contains(&x.abs().to_bits()) {
            x
        } else {
            0.
        }
    }

    /// Whether the host requested the single-precision signal path.
    pub const fn is_single(self) -> bool {
        matches!(self, Self::Single)
    }
}

/// One exact setting and the adjacent design ticks that consume it.
#[doc(hidden)]
#[derive(Debug, Clone, Copy)]
pub struct TickRun<const N: usize> {
    /// Normalized controls at the center of the input window.
    pub controls: [f32; N],
    /// Number of design ticks in this run, independent of host rate.
    pub len: usize,
    /// The preceding run used different settings.
    pub changed: bool,
}

/// Signal processing and per-instance state for an effect with `N` controls.
///
/// The [descriptor](crate::Descriptor) binds `N` to the control array length.
/// Allocate delay lines in [`Default`] so rendering can run without allocation.
pub trait Kernel<const N: usize>: Default + Send {
    /// Allocate the histories needed by one activation, before the first callback.
    fn prepared(_clock: Preparation) -> Self {
        Self::default()
    }

    /// Only independent channels may consume two control streams.
    #[doc(hidden)]
    const INDEPENDENT_CONTROLS: bool = false;

    /// One clean frame uses one callback, even inside a larger graph block.
    /// This gives block ramps a time base independent of the caller's splits.
    #[doc(hidden)]
    fn render_graph_frame(
        &mut self,
        rate: f64,
        [l, r]: [f64; 2],
        params: &[[f32; 2]; N],
    ) -> [f64; 2] {
        let (mut left, mut right) = ([l], [r]);
        self.render(
            Precision::Double,
            rate,
            &params.map(|p| p[0]),
            &mut left,
            &mut right,
        );
        [left[0], right[0]]
    }

    /// Allow the converter to group equal controls across host frames.
    /// Only opt in when this preserves per-tick state and ramp boundaries.
    #[doc(hidden)]
    const GROUP_TICKS: bool = false;

    /// Allow adjacent control runs to share a kernel invocation. Also
    /// requires GROUP_TICKS and preserves each render_ticks boundary.
    #[doc(hidden)]
    const GROUP_RUNS: bool = false;

    /// Up to eight consecutive runs in the same double-precision domain
    /// as render_ticks. The channel lengths equal the sum of run lengths.
    #[doc(hidden)]
    #[inline]
    fn render_runs(&mut self, rate: f64, runs: &[TickRun<N>], left: &mut [f64], right: &mut [f64]) {
        let mut first = 0;
        for run in runs {
            let end = first + run.len;
            self.render_ticks(
                rate,
                &run.controls,
                &mut left[first..end],
                &mut right[first..end],
                run.changed,
            );
            first = end;
        }
    }

    /// Separate an edit from its held tail by default. Grouped kernels
    /// update controls inside the sample loop or override this method
    /// to consume the first tick at the original ramp endpoint.
    #[doc(hidden)]
    #[inline]
    fn render_ticks(
        &mut self,
        rate: f64,
        params: &[f32; N],
        a: &mut [f64],
        b: &mut [f64],
        changed: bool,
    ) {
        let start = usize::from(!Self::GROUP_TICKS && changed && a.len() > 1);
        if start > 0 {
            self.render(Precision::Double, rate, params, &mut a[..1], &mut b[..1]);
        }
        self.render(
            Precision::Double,
            rate,
            params,
            &mut a[start..],
            &mut b[start..],
        );
    }

    #[doc(hidden)]
    fn accepts_curve(_rate: f64) -> bool {
        false
    }
    #[doc(hidden)]
    fn render_curve(
        &mut self,
        _precision: Precision,
        _rate: f64,
        _curve: &[[f32; N]],
        _left: &mut [f64],
        _right: &mut [f64],
    ) {
        unreachable!("opt-in only")
    }

    /// Before automation or scratch capacity splits a callback, offer its
    /// entire sanitized input once at the host precision. Render all parts
    /// in order. Only processors with within-block lookahead consume it.
    fn scan_block(&mut self, _input: &mut dyn ExactSizeIterator<Item = [f64; 2]>) {}

    /// Before rendering a partial block, supply the number of samples that
    /// follow this segment in the same host callback. Block ramps use this
    /// to retain their time base across unrelated automation boundaries.
    fn set_block_tail(&mut self, _frames: usize) {}

    /// Restore the initial state. Clear heap-backed histories in place
    /// when resetting on the audio thread.
    fn reset(&mut self) {
        *self = Self::default();
    }

    /// Process a block in place at `rate` Hz. [`Effect`] supplies normalized
    /// controls and nonempty channels of equal length.
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    );
}

/// A single channel of audio with its own history and random generator.
/// The host supplies the same controls to both instances of a stereo pair.
pub trait MonoKernel<const N: usize>: Default + Send {
    /// Allocate the histories needed by one activation, before the first callback.
    fn prepared(_clock: Preparation) -> Self {
        Self::default()
    }
    /// Allow the converter to group equal controls across host frames.
    /// Only opt in when this preserves per-tick state and ramp boundaries.
    #[doc(hidden)]
    const GROUP_TICKS: bool = false;

    /// Separate an edit from its held tail by default. Grouped kernels
    /// update controls inside the sample loop or override this method
    /// to consume the first tick at the original ramp endpoint.
    #[doc(hidden)]
    #[inline]
    fn render_ticks(&mut self, rate: f64, params: &[f32; N], a: &mut [f64], changed: bool) {
        let start = usize::from(!Self::GROUP_TICKS && changed && a.len() > 1);
        if start > 0 {
            self.render_mono(Precision::Double, rate, params, &mut a[..1]);
        }
        self.render_mono(Precision::Double, rate, params, &mut a[start..]);
    }

    #[doc(hidden)]
    fn accepts_curve(_rate: f64) -> bool {
        false
    }
    #[doc(hidden)]
    fn render_curve(&mut self, _rate: f64, _curve: &[[f32; N]], _samples: &mut [f64]) {
        unreachable!("opt-in only")
    }

    /// Before rendering a partial block, supply the number of samples that
    /// follow this segment in the same host callback. Block ramps use this
    /// to retain their time base across unrelated automation boundaries.
    fn set_block_tail(&mut self, _frames: usize) {}

    /// Restore the initial state, retaining any storage allocated at setup.
    fn reset(&mut self) {
        *self = Self::default();
    }

    /// Process one nonempty channel in place at the given sample rate in Hz.
    fn render_mono(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        samples: &mut [f64],
    );
}

/// Only the left slice is connected for a one-channel Audio Unit.
#[derive(Default)]
pub(crate) struct Single<T>(T);

impl<T: MonoKernel<N>, const N: usize> Kernel<N> for Single<T> {
    fn prepared(c: Preparation) -> Self {
        Self(T::prepared(c))
    }
    fn set_block_tail(&mut self, frames: usize) {
        self.0.set_block_tail(frames);
    }

    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        _right: &mut [f64],
    ) {
        self.0.render_mono(precision, rate, params, left);
    }
}

/// Two independent instances of a mono kernel, one per stereo channel.
/// [`Descriptor::mono`](crate::Descriptor::mono()) wraps the kernel automatically.
#[derive(Debug, Default)]
pub struct Dual<T>(T, T);

impl<T: MonoKernel<N>, const N: usize> Kernel<N> for Dual<T> {
    const INDEPENDENT_CONTROLS: bool = true;

    fn render_graph_frame(
        &mut self,
        rate: f64,
        [l, r]: [f64; 2],
        params: &[[f32; 2]; N],
    ) -> [f64; 2] {
        let (mut left, mut right) = ([l], [r]);
        self.0
            .render_mono(Precision::Double, rate, &params.map(|p| p[0]), &mut left);
        self.1
            .render_mono(Precision::Double, rate, &params.map(|p| p[1]), &mut right);
        [left[0], right[0]]
    }

    fn prepared(c: Preparation) -> Self {
        Self(T::prepared(c), T::prepared(c))
    }
    fn set_block_tail(&mut self, frames: usize) {
        self.0.set_block_tail(frames);
        self.1.set_block_tail(frames);
    }

    fn reset(&mut self) {
        self.0.reset();
        self.1.reset();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.render_mono(precision, rate, params, left);
        self.1.render_mono(precision, rate, params, right);
    }
}

struct Processor<T, const N: usize>(T, f64);

pub(crate) fn activate<T: Kernel<N> + 'static, const N: usize>(rate: f64) -> Box<dyn Effect> {
    let c = Preparation::new(rate);
    Box::new(Processor::<T, N>(T::prepared(c), c.0))
}

pub(crate) fn make<T: Kernel<N> + 'static, const N: usize>() -> Box<dyn Effect> {
    Box::new(Processor::<T, N>(T::default(), 0.))
}

impl<T: Kernel<N>, const N: usize> Effect for Processor<T, N> {
    fn scan_block(&mut self, input: &mut dyn ExactSizeIterator<Item = [f64; 2]>) {
        self.0.scan_block(input);
    }

    fn set_block_tail(&mut self, frames: usize) {
        self.0.set_block_tail(frames);
    }

    fn reset(&mut self) {
        self.0.reset();
    }
    fn process(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]) {
        self.process_block(Precision::Double, rate, params, left, right);
    }
    fn process_f32(&mut self, rate: f64, params: &[f32], left: &mut [f64], right: &mut [f64]) {
        self.process_block(Precision::Single, rate, params, left, right);
    }

    fn process_widened_f32(
        &mut self,
        rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let Some((rate, controls)) = block_controls::<N>(self.1, rate, params, left, right) else {
            return;
        };
        self.0
            .render(Precision::Single, rate, &controls, left, right);
    }
}

impl<T: Kernel<N>, const N: usize> Processor<T, N> {
    fn process_block(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let Some((rate, controls)) = block_controls::<N>(self.1, rate, params, left, right) else {
            return;
        };
        prepare(left, precision);
        prepare(right, precision);
        self.0.render(precision, rate, &controls, left, right);
        if precision.is_single() {
            round_to_float(left);
            round_to_float(right);
        }
    }
}

/// A host may reconstruct Hz from a clock period. A few ulps of roundoff
/// can switch a design clock from identity to resampling, or move a floor
/// or ceil by one frame. Recognize rates specified to the millihertz,
/// including pull-down rates such as 47,952.048. Leave finer settings
/// outside this tiny neighborhood and the supported-range check intact.
/// Render, bypass compensation and tail use the same value.
#[inline]
pub(crate) fn clock_rate(rate: f64) -> f64 {
    let hz = (rate * 1000.).round_ties_even() / 1000.;
    if rate.to_bits().abs_diff(hz.to_bits()) <= 4 {
        hz
    } else {
        rate
    }
}

// Validate the entire block before touching signal history or either channel.
fn block_controls<const N: usize>(
    prepared: f64,
    rate: f64,
    params: &[f32],
    left: &[f64],
    right: &[f64],
) -> Option<(f64, [f32; N])> {
    if left.is_empty() || left.len() != right.len() || !(44100.0..=192000.0).contains(&rate) {
        return None;
    }
    let rate = if rate == prepared {
        rate
    } else {
        let hz = clock_rate(rate);
        if prepared != 0. && hz != prepared {
            return None;
        }
        hz
    };
    let controls: &[f32; N] = params.try_into().ok()?;
    let mut valid = true;
    let values = controls.map(|x| {
        valid &= x.is_finite();
        x.clamp(0., 1.)
    });
    valid.then_some((rate, values))
}

fn prepare(samples: &mut [f64], precision: Precision) {
    if precision.is_single() {
        return round_to_float(samples);
    }
    for x in samples {
        *x = Precision::double_input(*x);
    }
}

// A subnormal float can widen to a normal double. Classify at the
// host precision before it can trigger a quantizer.
fn round_to_float(samples: &mut [f64]) {
    for x in samples {
        let rounded = *x as f32;
        *x = if rounded.is_normal() {
            f64::from(rounded)
        } else {
            0.0
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_clock_requires_reactivation_before_any_state_changes() {
        #[derive(Default)]
        struct Counter(u32);
        impl Kernel<0> for Counter {
            fn render(&mut self, _: Precision, _: f64, _: &[f32; 0], l: &mut [f64], _: &mut [f64]) {
                self.0 += 1;
                l.fill(f64::from(self.0));
            }
        }
        for rate in [47952.048_f64, 48000.] {
            let mut effect = activate::<Counter, 0>(rate);
            let mut sample = [0.5];
            effect.process(96000., &[], &mut sample, &mut [0.]);
            effect.process_f32(96000., &[], &mut sample, &mut [0.]);
            effect.process_widened_f32(96000., &[], &mut sample, &mut [0.]);
            assert_eq!(sample, [0.5]);
            effect.process(rate.next_up(), &[], &mut sample, &mut [0.]);
            assert_eq!(sample, [1.]);
        }
    }

    #[test]
    fn clock_roundoff_does_not_change_render_latency_or_tail() {
        fn frames(rate: f64) -> u32 {
            if rate == 48_000. { 0 } else { 48 }
        }
        let metadata = crate::Metadata::stereo("Clock", &[])
            .with_rate_dependent_latency(frames, 48)
            .with_tail(frames);
        for hz in [
            44_100_f64, 45_454.545, 47_952.048, 48_000., 64_000., 96_000., 192_000.,
        ] {
            for offset in -5i64..=5 {
                let rate = f64::from_bits(hz.to_bits().wrapping_add_signed(offset));
                let block = block_controls::<0>(0., rate, &[], &[0.], &[0.]);
                if !(44_100.0..=192_000.0).contains(&rate) {
                    assert!(block.is_none());
                    continue;
                }
                let expected = if offset.abs() <= 4 { hz } else { rate };
                assert_eq!(block.unwrap().0, expected);
                assert_eq!(metadata.latency_at(rate), frames(expected));
                assert_eq!(metadata.tail_at(rate), Some(frames(expected)));
            }
        }
        for rate in [44_100.01, 48_000. / 1.001, 48_000.5, 191_999.875_015] {
            assert_eq!(clock_rate(rate), rate);
        }
    }

    #[test]
    fn float_outputs_agree_with_the_native_normal_or_zero_rule() {
        let normal = f64::from(f32::MIN_POSITIVE);
        let mut samples = [
            normal,
            -normal,
            normal * 0.5,
            -normal * 0.5,
            -0.,
            f64::MAX,
            f64::NAN,
        ];
        round_to_float(&mut samples);
        assert_eq!(
            samples.map(f64::to_bits),
            [normal.to_bits(), (-normal).to_bits(), 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn finite_controls_clamp_without_changing_the_sign_of_zero() {
        let controls = |p: &[f32]| block_controls::<4>(48000., 48000., p, &[0.], &[0.]);
        let (_, values) = controls(&[-0., -1., 0.25, f32::MAX]).expect("four finite controls");
        assert_eq!(
            values.map(f32::to_bits),
            [-0., 0., 0.25, 1.].map(f32::to_bits)
        );
        for invalid in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            for i in 0..4 {
                let mut p = [0.5; 4];
                p[i] = invalid;
                assert!(controls(&p).is_none());
            }
        }
    }

    #[test]
    fn double_input_matches_float_overflow_rounding_on_both_sides() {
        let last = f64::from(f32::MAX);
        let halfway = (last + 2_f64.powi(128)) * 0.5;
        for value in [
            0.,
            f64::from_bits(1),
            f64::MIN_POSITIVE.next_down(),
            f64::MIN_POSITIVE,
            last,
            halfway.next_down(),
            halfway,
            halfway.next_up(),
            f64::MAX,
            f64::INFINITY,
            f64::NAN,
        ] {
            for x in [value, -value] {
                let expected = if x.is_normal() && (x as f32).is_finite() {
                    x
                } else {
                    0.
                };
                assert_eq!(Precision::double_input(x).to_bits(), expected.to_bits());
            }
        }
    }

    #[test]
    fn the_smallest_normal_sample_stays_in_its_own_precision() {
        let float_min = f64::from(f32::MIN_POSITIVE);
        let float_sub = f64::from(f32::from_bits(1));
        let input = [
            float_min,
            -float_min,
            float_sub,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            f64::MAX,
            f64::NAN,
        ];
        let mut single = input;
        let mut double = input;
        prepare(&mut single, Precision::Single);
        prepare(&mut double, Precision::Double);
        assert_eq!(single, [float_min, -float_min, 0., 0., 0., 0., 0.]);
        assert_eq!(
            double,
            [
                float_min,
                -float_min,
                float_sub,
                f64::MIN_POSITIVE,
                0.,
                0.,
                0.
            ]
        );
    }
}
