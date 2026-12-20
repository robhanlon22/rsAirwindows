//! Clock a nonlinear kernel on its design grid while keeping the
//! unmodified part of the input at full host bandwidth.
use super::parallel::{Bridge, HOST};
use crate::{Kernel, MonoKernel, Precision};

pub type Wet<T, const N: usize, const MIX: usize, const HZ: usize = 44100> =
    Calibrated<T, N, Linear<MIX>, HZ>;

/// The kernel produces a pure wet return. Both mix gains are applied
/// on the host grid, after the reconstruction filter.
pub type Return<
    T,
    const N: usize,
    const MIX: usize,
    const CENTER: bool = false,
    const HZ: usize = 44100,
> = Calibrated<T, N, Linear<MIX, CENTER>, HZ, Blend<MIX, CENTER>>;

/// The entire signal passes through a coupled network with no dry term.
/// A 192 kHz design needs WET = 256 to cover 48 periods at 44.1 kHz.
pub type Serial<T, const N: usize, const HZ: usize, const WET: usize = 128> =
    Calibrated<T, N, (), HZ, (), WET, 0>;

/// Only upsample at hosts slower than the reference. Short averaging
/// and resonator taps require two quadratures below their design rate.
/// A native FIR can already project them at or above it.
pub type MinimumRate<T, const N: usize, const HZ: usize> =
    Calibrated<T, N, (), HZ, Upscale, 128, 0>;

#[derive(Debug, Default)]
pub struct Upscale;
impl<const N: usize> Routing<N> for Upscale {
    const NATIVE_ABOVE: bool = true;
}

/// Use the longer conversion window on both sides of the gain cascade.
/// Keep the dry signal aligned to the additional four periods per side.
pub type Driven<T, const N: usize, const MIX: usize, const CENTER: bool = false> =
    Calibrated<T, N, Linear<MIX, CENTER>, 44100, HighGain, 64>;

#[derive(Debug, Default)]
pub struct HighGain;
impl<const N: usize> Routing<N> for HighGain {
    const HIGH_GAIN: bool = true;
}

/// For bass synthesizers whose low-band zero crossings drive a divider.
pub type Divided<T, const N: usize, R = T> = Calibrated<T, N, R, 44100, Divider>;

#[derive(Debug, Default)]
pub struct Divider;
impl<const N: usize> Routing<N> for Divider {
    const DIVIDER: bool = true;
}

pub fn minimum_latency<const HZ: usize>(rate: f64) -> u32 {
    if rate >= HZ as f64 {
        0
    } else {
        super::latency::<HZ>(rate)
    }
}

impl<const N: usize> Direct<N> for () {
    fn direct(_: [f64; 2], _: &[f32; N]) -> [f64; 2] {
        [0.; 2]
    }
}

/// The part of the output that can bypass both conversion filters.
/// A more complex mix can also include subtracted or mid/side audio.
pub trait Direct<const N: usize>: Default + Send {
    /// Apply an input-domain limit before a rejected sample can enter
    /// either the interpolation window or the full-band dry history.
    fn admit(input: [f64; 2]) -> [f64; 2] {
        input
    }
    /// Bound an overload before it spreads into neighboring samples.
    /// This limit never touches the separate dry signal.
    fn send(input: [f64; 2]) -> [f64; 2] {
        input
    }
    /// Enforce an output ceiling after the interpolation filter.
    fn finish(output: [f64; 2]) -> [f64; 2] {
        output
    }
    /// Normalized distance from bypass for an additional insert, such
    /// as CStrip's tape offset when its filter is open.
    fn bypass_distance(_controls: &[f32; N]) -> f64 {
        0.
    }
    fn direct(input: [f64; 2], controls: &[f32; N]) -> [f64; 2];
}

#[derive(Debug, Default)]
pub struct Linear<const MIX: usize, const CENTER: bool = false>;
impl<const N: usize, const MIX: usize, const CENTER: bool> Direct<N> for Linear<MIX, CENTER> {
    fn direct(input: [f64; 2], controls: &[f32; N]) -> [f64; 2] {
        const {
            assert!(MIX < N);
        }
        let dry = 1. - f64::from(controls[MIX]);
        let gain = if CENTER { (2. * dry).min(1.) } else { dry };
        input.map(|v| v * gain)
    }
}

/// For a separate wet return, delay the host mix alongside the dry
/// samples. The last wet sample cannot ring into a fully dry frame.
/// With `UNITY_CENTER` both dry and wet reach unity at the midpoint.
/// The angle, fader or pre-cabinet send inside the kernel still sees
/// the controls at the center of its input window.
#[derive(Debug)]
pub struct Blend<const MIX: usize, const UNITY_CENTER: bool = false>([f32; HOST]);
impl<const MIX: usize, const UNITY_CENTER: bool> Default for Blend<MIX, UNITY_CENTER> {
    fn default() -> Self {
        Self([0.; HOST])
    }
}

pub(crate) trait Routing<const N: usize>: Default + Send {
    const SEPARATE: bool = false;
    const LOOKAHEAD: bool = false;
    const PER_TICK: bool = false;
    const NATIVE_ABOVE: bool = false;
    const DIVIDER: bool = false;
    const HIGH_GAIN: bool = false;
    /// Advance any analysis-side control history while the design kernel
    /// runs directly, in case the host changes rate without a reset.
    fn native(&mut self, _: &[f32; N], _: usize) {}
    /// Inspect a design frame after analysis. Only zero-sensitive processors
    /// need to consult source samples around the center of its window.
    fn analyzed(
        &mut self,
        input: [f64; 2],
        _: &[f32; N],
        _: impl FnOnce() -> [bool; 2],
    ) -> [f64; 2] {
        input
    }
    fn controls(&mut self, p: [f32; N], _input: [f64; 2]) -> [f32; N] {
        p
    }
    fn direct<R: Direct<N>>(
        &mut self,
        input: [f64; 2],
        controls: &[f32; N],
        _: f64,
        _: bool,
    ) -> [f64; 2] {
        R::direct(input, controls)
    }
    fn level(&mut self, _: &[f32; N], _: (usize, usize)) -> f64 {
        1.
    }
}
impl<const N: usize> Routing<N> for () {}

/// A zero setting (one with INVERT) bypasses an entire stage.
/// R supplies that stage's full-band path. Its internal fade already
/// blends the output. Match the amount of input removed before synthesis
/// to the full-band input restored at the host. A hard split would put a
/// step through just one of the interpolation filters.
pub type Switched<
    T,
    const N: usize,
    const SLOT: usize,
    const HZ: usize,
    const INVERT: bool = false,
    R = super::Unity,
> = Calibrated<T, N, R, HZ, Bypass<SLOT, INVERT, false>>;

/// Keep the host and design paths complementary when an open
/// filter uses ramp::engagement to blend into its dry endpoint.
pub type Tapered<
    T,
    const N: usize,
    const SLOT: usize,
    const HZ: usize,
    const INVERT: bool = false,
    R = super::Unity,
> = Calibrated<T, N, R, HZ, Bypass<SLOT, INVERT, true>>;

#[derive(Debug, Default)]
pub struct Bypass<const SLOT: usize, const INVERT: bool, const TAPER: bool> {
    host: crate::ramp::Switch,
    design: crate::ramp::Switch,
}
impl<const SLOT: usize, const INVERT: bool, const TAPER: bool, const N: usize> Routing<N>
    for Bypass<SLOT, INVERT, TAPER>
{
    fn direct<R: Direct<N>>(
        &mut self,
        input: [f64; 2],
        controls: &[f32; N],
        rate: f64,
        design: bool,
    ) -> [f64; 2] {
        const {
            assert!(SLOT < N);
        }
        let fade = if design {
            &mut self.design
        } else {
            &mut self.host
        };
        let endpoint = if INVERT { 1. } else { 0. };
        let distance = (f64::from(controls[SLOT]) - endpoint)
            .abs()
            .max(R::bypass_distance(controls));
        let gain = if TAPER {
            fade.toward(1. - crate::ramp::engagement(distance), rate)
        } else {
            fade.advance(distance == 0., rate)
        };
        if gain == 0. {
            return [0.; 2];
        }
        R::direct(input, controls).map(|x| x * gain)
    }
}

impl<const N: usize, const MIX: usize, const UNITY_CENTER: bool> Routing<N>
    for Blend<MIX, UNITY_CENTER>
{
    const SEPARATE: bool = true;
    fn level(&mut self, p: &[f32; N], (write, read): (usize, usize)) -> f64 {
        const {
            assert!(MIX < N);
        }
        self.0[write] = p[MIX];
        let value = f64::from(self.0[read]);
        if UNITY_CENTER {
            (2. * value).min(1.)
        } else {
            value
        }
    }
}

/// Keep the wet/dry mix in the kernel while extracting the portion
/// that can pass at native bandwidth. The balance supplies the immediate
/// wet contribution and the dry gain, which may have opposite signs.
/// Each clock ramps the split to avoid a step during a live change.
pub type RampedSplit<T, const N: usize, Law = T, const HZ: usize = 44100> =
    Calibrated<T, N, (), HZ, Feed<Law, N>>;

#[derive(Debug, Default)]
pub struct Feed<Law, const N: usize> {
    controls: [crate::ramp::Controls<2>; 2],
    last: [Option<([f32; N], [f64; 2])>; 2],
    law: std::marker::PhantomData<Law>,
}

impl<const N: usize, Law: Balance<N> + Default> Routing<N> for Feed<Law, N> {
    fn direct<R: Direct<N>>(
        &mut self,
        input: [f64; 2],
        p: &[f32; N],
        rate: f64,
        design: bool,
    ) -> [f64; 2] {
        let slot = usize::from(design);
        // An EQ can have dozens of taps. Recompute its asymptotic
        // response on control changes, never once per held sample.
        let targets = match self.last[slot] {
            Some((old, gains)) if &old == p => gains,
            _ => {
                let gains = Law::gains(p);
                self.last[slot] = Some((*p, gains));
                gains
            }
        };
        let [wet, dry] = self.controls[slot].follow(targets, rate);
        input.map(|x| x * (wet + dry))
    }
}

/// Keep a limiter's one design-frame lookahead and a full-band
/// path aligned. Use aligned_latency for the descriptor. A lookahead
/// is held on each branch before subtracting and restoring the direct
/// contribution. Only the unconverted branch counts in whole frames.
pub type Lookahead<T, const N: usize, R, const HZ: usize = 44100, const WET: usize = 128> =
    Calibrated<T, N, R, HZ, Delay, WET>;

#[derive(Debug, Default)]
pub struct Delay([f64; 2]);
impl<const N: usize> Routing<N> for Delay {
    const LOOKAHEAD: bool = true;
    fn direct<R: Direct<N>>(
        &mut self,
        input: [f64; 2],
        p: &[f32; N],
        _: f64,
        design: bool,
    ) -> [f64; 2] {
        let direct = R::direct(input, p);
        if design {
            std::mem::replace(&mut self.0, direct)
        } else {
            direct
        }
    }
}

/// Run one tank on its 44.1 kHz grid. Smooth the two output gains on
/// the host, preserving the curve and the order of the original faders.
/// The kernel supplies only the wet return. An input send, if present,
/// still uses the settings at each design tick.
pub type Ramped<T, const N: usize, Law, R = ()> = Calibrated<T, N, R, 44100, Levels<Law>, 64>;

pub trait Balance<const N: usize>: Send {
    /// Wet and dry gains, before smoothing.
    fn gains(p: &[f32; N]) -> [f64; 2];
}

impl<const N: usize, const MIX: usize, const CENTER: bool> Balance<N> for Linear<MIX, CENTER> {
    fn gains(p: &[f32; N]) -> [f64; 2] {
        const {
            assert!(MIX < N);
        }
        let wet = f64::from(p[MIX]);
        if CENTER {
            [(2. * wet).min(1.), (2. - 2. * wet).min(1.)]
        } else {
            [wet, 1. - wet]
        }
    }
}

#[derive(Debug)]
pub struct Levels<Law> {
    levels: crate::ramp::Controls<2>,
    wet: f64,
    delayed: [f64; HOST],
    law: std::marker::PhantomData<Law>,
}

impl<Law> Default for Levels<Law> {
    fn default() -> Self {
        Self {
            levels: Default::default(),
            wet: 0.,
            delayed: [0.; HOST],
            law: std::marker::PhantomData,
        }
    }
}

impl<const N: usize, Law: Balance<N>> Routing<N> for Levels<Law> {
    const SEPARATE: bool = true;

    #[inline]
    fn direct<R: Direct<N>>(
        &mut self,
        input: [f64; 2],
        controls: &[f32; N],
        rate: f64,
        _: bool,
    ) -> [f64; 2] {
        // Capture both gains on this very frame. The dry sample carries
        // its own level through the converter's existing delay line.
        let [wet, dry] = self.levels.follow(Law::gains(controls), rate);
        self.wet = wet;
        input.map(|x| x * dry)
    }

    #[inline]
    fn level(&mut self, _: &[f32; N], (write, read): (usize, usize)) -> f64 {
        self.delayed[write] = self.wet;
        self.delayed[read]
    }
}

/// Only kernels with independent sample updates can use this path.
#[derive(Debug)]
pub struct Calibrated<
    T,
    const N: usize,
    R = T,
    const HZ: usize = 44100,
    P = (),
    const WET: usize = 128,
    const DRY: usize = HOST,
> {
    wet: T,
    post: P,
    last: Option<[f32; N]>,
    converter: Bridge<[f32; N], HZ, WET, DRY>,
    routing: std::marker::PhantomData<R>,
}

impl<
    T: Default,
    const N: usize,
    R,
    const HZ: usize,
    P: Routing<N>,
    const WET: usize,
    const DRY: usize,
> Default for Calibrated<T, N, R, HZ, P, WET, DRY>
{
    fn default() -> Self {
        Self::new(crate::Preparation::default())
    }
}

impl<T, const N: usize, R, const HZ: usize, P, const WET: usize, const DRY: usize>
    Calibrated<T, N, R, HZ, P, WET, DRY>
{
    fn new(clock: crate::Preparation) -> Self
    where
        T: Default,
        P: Routing<N>,
    {
        // A minimum-rate kernel stays native on a faster host. It needs
        // the same empty converter as at the design clock.
        let converter_clock = if P::NATIVE_ABOVE && clock.0 > HZ as f64 {
            crate::Preparation::new(HZ as f64)
        } else {
            clock
        };
        Self {
            wet: T::default(),
            post: P::default(),
            last: None,
            converter: Bridge::fixed(P::HIGH_GAIN, converter_clock),
            routing: std::marker::PhantomData,
        }
    }

    /// Initialize the analysis window at the first non-silent input.
    /// Only use this before the wet state is active. This leaves the
    /// native foreground, output gains and sample clock untouched.
    pub(crate) fn prime(&mut self, controls: [f32; N]) {
        self.converter.prime(controls);
    }
}

impl<
    T: Kernel<N>,
    const N: usize,
    R: Direct<N>,
    const HZ: usize,
    P: Routing<N>,
    const WET: usize,
    const DRY: usize,
> Kernel<N> for Calibrated<T, N, R, HZ, P, WET, DRY>
{
    fn prepared(clock: crate::Preparation) -> Self {
        Self::new(clock)
    }
    #[inline]
    fn accepts_curve(rate: f64) -> bool {
        HZ <= 96000 && rate != HZ as f64 && !(P::NATIVE_ABOVE && rate > HZ as f64)
    }
    #[inline]
    fn render_curve(&mut self, rate: f64, curve: &[[f32; N]], left: &mut [f64], right: &mut [f64]) {
        self.converter.start_at_zero(rate);
        let len = left.len();
        assert!(len <= 32);
        convert_slice::<32, TICKS, N, R, HZ, P, WET, DRY, true>(
            &mut self.post,
            &mut self.last,
            &mut self.converter,
            curve,
            T::GROUP_TICKS,
            [left, right],
            |controls, a, b, changed| self.wet.render_ticks(HZ as f64, controls, a, b, changed),
        );
    }
    fn reset(&mut self) {
        self.wet.reset();
        self.converter.reset();
        self.post = P::default();
        self.last = None;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.converter.start_at_zero(rate);
        if !P::SEPARATE
            && !P::PER_TICK
            && (rate == HZ as f64 || (P::NATIVE_ABOVE && rate > HZ as f64))
        {
            self.post.native(params, left.len());
            self.last = Some(*params);
            self.wet.render(precision, rate, params, left, right);
            return;
        }
        convert::<N, R, HZ, P, WET, DRY>(
            &mut self.post,
            &mut self.last,
            &mut self.converter,
            params,
            left,
            right,
            |controls, a, b, changed| self.wet.render_ticks(HZ as f64, controls, a, b, changed),
        );
    }
}

impl<
    T: MonoKernel<N>,
    const N: usize,
    R: Direct<N>,
    const HZ: usize,
    P: Routing<N>,
    const WET: usize,
    const DRY: usize,
> MonoKernel<N> for Calibrated<T, N, R, HZ, P, WET, DRY>
{
    fn prepared(clock: crate::Preparation) -> Self {
        Self::new(clock)
    }
    #[inline]
    fn accepts_curve(rate: f64) -> bool {
        HZ <= 96000 && rate != HZ as f64 && !(P::NATIVE_ABOVE && rate > HZ as f64)
    }
    #[inline]
    fn render_curve(&mut self, rate: f64, curve: &[[f32; N]], left: &mut [f64]) {
        self.converter.start_at_zero(rate);
        let len = left.len();
        assert!(len <= 32);
        convert_slice::<32, TICKS, N, R, HZ, P, WET, DRY, true>(
            &mut self.post,
            &mut self.last,
            &mut self.converter,
            curve,
            T::GROUP_TICKS,
            [left, &mut [0.; 32][..len]],
            |controls, a, _b, changed| self.wet.render_ticks(HZ as f64, controls, a, changed),
        );
    }
    fn reset(&mut self) {
        self.wet.reset();
        self.converter.reset();
        self.post = P::default();
        self.last = None;
    }
    fn render_mono(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        samples: &mut [f64],
    ) {
        self.converter.start_at_zero(rate);
        if !P::SEPARATE
            && !P::PER_TICK
            && (rate == HZ as f64 || (P::NATIVE_ABOVE && rate > HZ as f64))
        {
            self.post.native(params, samples.len());
            self.last = Some(*params);
            self.wet.render_mono(precision, rate, params, samples);
            return;
        }
        for left in samples.chunks_mut(BLOCK) {
            let mut empty = [0.; BLOCK];
            convert::<N, R, HZ, P, WET, DRY>(
                &mut self.post,
                &mut self.last,
                &mut self.converter,
                params,
                left,
                &mut empty[..left.len()],
                |controls, a, _, changed| self.wet.render_ticks(HZ as f64, controls, a, changed),
            );
        }
    }
}

// Group consecutive ticks that have identical controls. This avoids
// rebuilding an entire EQ per sample under a held preset. Reconstruct in
// order, using only the ticks that had arrived by each host frame.
const BLOCK: usize = 32;
const TICKS: usize = (BLOCK * 96000).div_ceil(44100);

fn convert<
    const N: usize,
    R: Direct<N>,
    const HZ: usize,
    P: Routing<N>,
    const WET: usize,
    const DRY: usize,
>(
    post: &mut P,
    last: &mut Option<[f32; N]>,
    converter: &mut Bridge<[f32; N], HZ, WET, DRY>,
    params: &[f32; N],
    left: &mut [f64],
    right: &mut [f64],
    run_kernel: impl FnMut(&[f32; N], &mut [f64], &mut [f64], bool),
) {
    // Automation usually advances exactly one frame. Size the scratch
    // arrays for just that call, preserving the original grouping of ticks.
    if left.len() == 1 {
        if HZ <= 44100 || converter.rate() >= HZ as f64 {
            return convert_slice::<1, 1, N, R, HZ, P, WET, DRY, false>(
                post,
                last,
                converter,
                std::slice::from_ref(params),
                false,
                [left, right],
                run_kernel,
            );
        }
        return convert_slice::<1, 5, N, R, HZ, P, WET, DRY, false>(
            post,
            last,
            converter,
            std::slice::from_ref(params),
            false,
            [left, right],
            run_kernel,
        );
    }
    convert_slice::<BLOCK, TICKS, N, R, HZ, P, WET, DRY, false>(
        post,
        last,
        converter,
        std::slice::from_ref(params),
        false,
        [left, right],
        run_kernel,
    );
}

fn convert_slice<
    const BLOCK: usize,
    const TICKS: usize,
    const N: usize,
    R: Direct<N>,
    const HZ: usize,
    P: Routing<N>,
    const WET: usize,
    const DRY: usize,
    const DENSE: bool,
>(
    post: &mut P,
    last: &mut Option<[f32; N]>,
    converter: &mut Bridge<[f32; N], HZ, WET, DRY>,
    curve: &[[f32; N]],
    group_ticks: bool,
    [left, right]: [&mut [f64]; 2],
    mut run_kernel: impl FnMut(&[f32; N], &mut [f64], &mut [f64], bool),
) {
    let (delay, offset) = if P::LOOKAHEAD {
        super::alignment::<HZ, 1>(converter.rate())
    } else {
        (0, 0.)
    };
    // Some cores still interpolate coefficients over their callback.
    // The last tick of a control ramp can share a run with held ticks.
    // Commit an edit on its own tick before batching the constant tail.
    let mut render = |controls: &[f32; N], a: &mut [f64], b: &mut [f64]| {
        let changed = last.as_ref().is_some_and(|old| old != controls);
        *last = Some(*controls);
        run_kernel(controls, a, b, changed);
    };
    // Keep the same bounded scratch arrays. At 192 kHz the maximum
    // 16-frame burst is ceil(16 * 192000 / 44100) = 70 design ticks.
    let block = if HZ > 96000 && BLOCK > 1 {
        BLOCK / 2
    } else {
        BLOCK
    };
    for (left, right) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        let mut a = [0.; TICKS];
        let mut b = [0.; TICKS];
        let mut subtract = [[0.; 2]; TICKS];
        let mut phase = [0.; BLOCK];
        let mut gain = [1.; BLOCK];
        let mut end = [0; BLOCK];
        let mut count = 0;
        let mut start = 0;
        let mut run = curve[0];
        // Only the midpoint needs a forecast when each host frame
        // supplies two ticks. The integral tick is read by next().
        let doubled = converter.doubled();
        let mut ready = None;
        let mut next = 0;
        let mut first = 0;
        for i in 0..left.len() {
            let position = if doubled { i } else { count };
            if BLOCK >= 4 && i == next {
                ready = converter.forecast(left.len() - i, |j| {
                    R::send(R::admit([left[i + j], right[i + j]]))
                });
                if let Some((_, span)) = ready {
                    next = i + span;
                    first = position;
                }
            }
            let (l, r) = (&mut left[i], &mut right[i]);
            let params = if DENSE { &curve[i] } else { &curve[0] };
            let raw = R::admit([*l, *r]);
            // A per-bank control can require the tick loop even at
            // unity rate. There is no resampling to compensate then.
            let split = !P::PER_TICK || converter.rate() != HZ as f64;
            let direct = if split {
                post.direct::<R>(raw, params, converter.rate(), false)
            } else {
                [0.; 2]
            };
            let mut tick = converter.capture_ready(
                R::send(raw),
                direct,
                *params,
                ready.as_ref().map(|(frames, _)| frames[position - first]),
            );
            while let Some((frame, controls)) = tick {
                let controls = post.controls(controls, converter.input_at_tick(frame));
                if run != controls {
                    if start < count {
                        render(&run, &mut a[start..count], &mut b[start..count]);
                    }
                    start = count;
                    run = controls;
                }
                let frame = if P::DIVIDER {
                    converter.divider_input(frame)
                } else {
                    post.analyzed(frame, &controls, || converter.silent_interval())
                };
                [a[count], b[count]] = frame;
                if !P::SEPARATE && split {
                    subtract[count] = post.direct::<R>(frame, &controls, HZ as f64, true);
                }
                count += 1;
                tick = converter.next();
            }
            if DENSE && !group_ticks && start < count {
                render(&run, &mut a[start..count], &mut b[start..count]);
                start = count;
            }
            [*l, *r] = converter.delayed_direct(delay);
            gain[i] = post.level(params, converter.indices());
            phase[i] = converter.phase();
            end[i] = count;
        }
        if start < count {
            render(&run, &mut a[start..count], &mut b[start..count]);
        }
        let mut pushed = 0;
        let mut index = 0;
        // The final tick of each group is the common read head. Earlier
        // lanes use their own phase and a lag measured in design ticks.
        // Lookahead also has a fractional offset, so it stays scalar.
        if BLOCK >= 4 && !P::LOOKAHEAD && converter.grouped_return() {
            while index + 4 <= left.len() {
                let last = end[index + 3];
                while pushed < last {
                    let [dl, dr] = subtract[pushed];
                    converter.push([a[pushed] - dl, b[pushed] - dr]);
                    pushed += 1;
                }
                let times = std::array::from_fn(|j| phase[index + j]);
                let lag = std::array::from_fn(|j| last - end[index + j]);
                let wet = converter.reconstruct4(times, lag);
                for (j, [x, y]) in wet.into_iter().enumerate() {
                    let i = index + j;
                    [left[i], right[i]] =
                        R::finish([left[i] + x * gain[i], right[i] + y * gain[i]]);
                }
                index += 4;
            }
        }
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate().skip(index) {
            while pushed < end[i] {
                let [dl, dr] = subtract[pushed];
                converter.push([a[pushed] - dl, b[pushed] - dr]);
                pushed += 1;
            }
            let [x, y] = converter.reconstruct(phase[i], offset);
            [*l, *r] = R::finish([*l + x * gain[i], *r + y * gain[i]]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resample::latency;

    #[test]
    fn grouped_windows_match_single_frames_bit_for_bit() {
        #[derive(Default)]
        struct Probe([f64; 2]);
        impl Kernel<1> for Probe {
            fn render(
                &mut self,
                _: Precision,
                _: f64,
                p: &[f32; 1],
                left: &mut [f64],
                right: &mut [f64],
            ) {
                for (l, r) in left.iter_mut().zip(right) {
                    let a = 0.7 * self.0[0] + *l * f64::from(p[0]);
                    let b = -0.31 * self.0[1] + *r - a * 0.13;
                    self.0 = [a, b];
                    [*l, *r] = self.0;
                }
            }
        }
        fn check<const HZ: usize, const WET: usize>(host: f64) {
            let render = |step| {
                let mut fx = Serial::<Probe, 1, HZ, WET>::prepared(crate::Preparation::new(host));
                let mut a: [f64; 2077] = std::array::from_fn(|i| (i as f64 * 0.73).sin());
                let mut b = a.map(|v| v * v - 0.25);
                // Vary control boundaries and force partial groups across the ring wrap.
                for (i, (x, y)) in a.chunks_mut(67).zip(b.chunks_mut(67)).enumerate() {
                    for (l, r) in x.chunks_mut(step).zip(y.chunks_mut(step)) {
                        fx.render(Precision::Double, host, &[(i % 11) as f32 / 10.], l, r);
                    }
                }
                (a.map(f64::to_bits), b.map(f64::to_bits))
            };
            let reference = render(1);
            for step in [7, 32] {
                assert!(
                    reference == render(step),
                    "{HZ} Hz design at {host} Hz, block {step}"
                );
            }
        }
        for host in [
            44100., 48000., 88200., 96000., 132300., 176400., 192000., 47952.048,
        ] {
            check::<44100, 64>(host);
            check::<48000, 64>(host);
            check::<96000, 128>(host);
            check::<192000, 256>(host);
        }
    }

    #[derive(Default)]
    struct Nonlinear;

    impl Kernel<4> for Nonlinear {
        fn render(
            &mut self,
            _: Precision,
            rate: f64,
            params: &[f32; 4],
            left: &mut [f64],
            right: &mut [f64],
        ) {
            assert_eq!(rate, 96000.);
            for x in left.iter_mut().chain(right) {
                *x = (*x * f64::from(params[0])).tanh() + 0.1;
            }
        }
    }

    #[test]
    fn a_one_tick_lookahead_aligns_the_wet_impulse_and_the_full_band_dry() {
        #[derive(Default)]
        struct Pending([f64; 2]);
        impl Kernel<0> for Pending {
            fn render(&mut self, _: Precision, _: f64, _: &[f32; 0], l: &mut [f64], r: &mut [f64]) {
                for (x, y) in l.iter_mut().zip(r) {
                    [*x, *y] = std::mem::replace(&mut self.0, [2. * *x, *y]);
                }
            }
        }
        fn check<const HZ: usize, const WET: usize>() {
            for rate in [
                44100., 47933.625, 48000., 66149., 66150., 88200., 96000., 176400., 192000.,
            ] {
                let mut processor =
                    Lookahead::<Pending, 0, crate::resample::Unity, HZ, WET>::prepared(
                        crate::Preparation::new(rate),
                    );
                let mut left = [0.; 640];
                left[217] = 1.;
                let mut right = left;
                for (a, b) in left.chunks_mut(37).zip(right.chunks_mut(37)) {
                    processor.render(Precision::Double, rate, &[], a, b);
                }
                let arrival = 217 + crate::resample::aligned_latency::<HZ>(rate) as usize;
                let mut dry = [0.; 640];
                dry[arrival] = 1.;
                assert_eq!(right, dry);
                // The wet impulse is band limited but centered at the
                // very same instant as the unfiltered channel.
                left[arrival] -= 1.;
                let mut response = [0., 0.];
                for (i, x) in left.iter().enumerate() {
                    let radians =
                        (i as f64 - arrival as f64) * std::f64::consts::TAU * 9870. / rate;
                    let (sin, cos) = radians.sin_cos();
                    response[0] += x * cos;
                    response[1] += x * sin;
                }
                assert!(
                    (response[0] - 1.).abs() < 0.00004 && response[1].abs() < 0.00001,
                    "{HZ} at {rate}: {response:?}"
                );
                assert!(left[arrival] > 0.2);
            }
        }
        check::<44100, 128>();
        check::<96000, 128>();
        check::<192000, 256>();
    }

    #[test]
    fn a_post_mix_switch_has_no_wet_spill_and_is_independent_of_callback_size() {
        let input: [f64; 512] = std::array::from_fn(|i| (i as f64 * 1.87).sin());
        for rate in [44100., 48000., 88200., 96000., 96001., 176400., 192000.] {
            let render = |chunk| {
                let mut path = Return::<Nonlinear, 4, 3, false, 96000>::default();
                let mut left = input;
                let mut right = input.map(|x| -x);
                for (range, drive, mix) in [
                    (0..137, 0.5, 1.),
                    (137..199, 0.7, 0.),
                    (199..251, 0.1, 1.),
                    (251..512, 0.9, 0.),
                ] {
                    for (a, b) in left[range.clone()]
                        .chunks_mut(chunk)
                        .zip(right[range].chunks_mut(chunk))
                    {
                        path.render(Precision::Double, rate, &[drive, 0., 0., mix], a, b);
                    }
                }
                (left, right)
            };
            let (left, right) = render(1);
            assert_eq!((left, right), render(111));
            let delay = latency::<96000>(rate) as usize;
            assert!((left[delay + 100] - input[100]).abs() > 0.1);
            for i in (137..199).chain(251..512 - delay) {
                assert_eq!(left[delay + i], input[i]);
                assert_eq!(right[delay + i], -input[i]);
            }
        }
    }
}
