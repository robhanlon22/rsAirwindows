//! Clock a nonlinear kernel on its design grid while keeping the
//! unmodified part of the input at full host bandwidth.
use super::parallel::{Bridge, Circular, HOST};
use crate::{Kernel, MonoKernel, Precision};

pub type Wet<T, const N: usize, const MIX: usize, const HZ: usize = 44100> =
    Calibrated<T, N, Linear<MIX>, HZ>;

/// Keep immediate mix edits on the host clock. The native kernel still
/// applies its own mix and output dither at 44.1 kHz.
pub type SteppedWet<
    T,
    const N: usize,
    const MIX: usize,
    R = Linear<MIX>,
    const DEPTH: bool = false,
> = Calibrated<T, N, R, 44100, SteppedBlend<MIX, DEPTH>>;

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
    const PLAIN: bool = true;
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
    const ZERO_DRY: bool = true;

    fn direct(_: [f64; 2], _: &[f32; N]) -> [f64; 2] {
        [0.; 2]
    }
}

/// The part of the output that can bypass both conversion filters.
/// A more complex mix can also include subtracted or mid/side audio.
pub trait Direct<const N: usize>: Default + Send {
    /// The direct term is always zero. Admission, send and the
    /// output ceiling are independent and still run as usual.
    const ZERO_DRY: bool = false;
    /// Run a complete stereo kernel directly when the stage that
    /// requires a design clock is disabled at the host rate.
    fn use_host_clock(_rate: f64) -> bool {
        false
    }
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
pub struct Blend<const MIX: usize, const UNITY_CENTER: bool = false>(Circular<f32>);
impl<const MIX: usize, const UNITY_CENTER: bool> Default for Blend<MIX, UNITY_CENTER> {
    fn default() -> Self {
        Self(Circular::new(0., HOST))
    }
}

pub(crate) trait Routing<const N: usize>: Default + Send {
    /// Host frames retained for the mix, including the current frame.
    fn prepared(_len: usize) -> Self {
        Self::default()
    }
    /// Clear in place. Heap-backed routing must keep its active capacity.
    fn clear(&mut self) {
        *self = Self::default();
    }

    /// The Direct implementation alone determines both dry terms.
    /// There is no extra mix, latency or analysis-side control state.
    const PLAIN: bool = false;
    /// The host alone applies both mix gains. There is no analysis
    /// or design-side state outside the inner kernel.
    const HOST_MIX: bool = false;
    const SEPARATE: bool = false;
    const LOOKAHEAD: bool = false;
    const PER_TICK: bool = false;
    const NATIVE_ABOVE: bool = false;
    const DIVIDER: bool = false;
    const HIGH_GAIN: bool = false;
    #[inline]
    fn zero_dry<R: Direct<N>>() -> bool {
        Self::PLAIN && R::ZERO_DRY
    }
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
impl<const N: usize> Routing<N> for () {
    const PLAIN: bool = true;
}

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
    fn prepared(len: usize) -> Self {
        Self(Circular::new(0., len))
    }
    fn clear(&mut self) {
        self.0.fill(0.);
    }
    const HOST_MIX: bool = true;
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

/// A design tick may skip a one-frame gate. Feed the filter at full wet
/// and delay the requested balance alongside the unfiltered input.
/// On the original Z filters only the first stage controls that balance.
/// Keep higher stage counts intact, even when the host changes Depth.
#[derive(Debug, Default)]
pub struct SteppedBlend<const MIX: usize, const DEPTH: bool> {
    mix: Blend<MIX>,
    started: bool,
}

impl<const N: usize, const MIX: usize, const DEPTH: bool> Routing<N> for SteppedBlend<MIX, DEPTH> {
    fn prepared(len: usize) -> Self {
        Self {
            mix: <Blend<MIX> as Routing<N>>::prepared(len),
            started: false,
        }
    }

    fn clear(&mut self) {
        self.started = false;
    }

    fn controls(&mut self, mut p: [f32; N], _: [f64; 2]) -> [f32; N] {
        p[MIX] = if DEPTH { p[MIX].max(0.5) } else { 1. };
        p
    }

    fn level(&mut self, p: &[f32; N], indices: (usize, usize)) -> f64 {
        if !self.started {
            // Keep the leading half of the first reconstruction window.
            self.mix.0.fill(p[MIX]);
            self.started = true;
        }
        let control = self.mix.level(p, indices);
        if DEPTH {
            (control.powf(2.) * 4.).min(1.)
        } else {
            control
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
    delayed: Circular<f64>,
    law: std::marker::PhantomData<Law>,
}

impl<Law> Default for Levels<Law> {
    fn default() -> Self {
        Self::new(HOST)
    }
}
impl<Law> Levels<Law> {
    fn new(len: usize) -> Self {
        Self {
            levels: Default::default(),
            wet: 0.,
            delayed: Circular::new(0., len),
            law: std::marker::PhantomData,
        }
    }
}

impl<const N: usize, Law: Balance<N>> Routing<N> for Levels<Law> {
    fn prepared(len: usize) -> Self {
        Self::new(len)
    }
    fn clear(&mut self) {
        self.levels = Default::default();
        self.wet = 0.;
        self.delayed.fill(0.);
    }

    const HOST_MIX: bool = true;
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
        Self::new(crate::Preparation::default(), true)
    }
}

impl<T, const N: usize, R, const HZ: usize, P, const WET: usize, const DRY: usize>
    Calibrated<T, N, R, HZ, P, WET, DRY>
{
    fn new(clock: crate::Preparation, retain_dry: bool) -> Self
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
            post: P::prepared(super::parallel::capacity::<HZ>(
                P::HIGH_GAIN,
                converter_clock.0,
            )),
            last: None,
            converter: Bridge::routed(P::HIGH_GAIN, converter_clock, retain_dry),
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
        let clock = if clock.0 > 0. && R::use_host_clock(clock.0) {
            crate::Preparation::new(HZ as f64)
        } else {
            clock
        };
        Self::new(clock, !P::zero_dry::<R>())
    }
    #[inline]
    fn accepts_curve(rate: f64) -> bool {
        HZ <= 96000
            && !R::use_host_clock(rate)
            && (rate != HZ as f64 || (P::HOST_MIX && DRY > 0 && T::GROUP_RUNS && T::GROUP_TICKS))
            && !(P::NATIVE_ABOVE && rate > HZ as f64)
    }
    #[inline]
    fn render_curve(
        &mut self,
        _precision: Precision,
        rate: f64,
        curve: &[[f32; N]],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.converter.start_at_zero(rate);
        let len = left.len();
        assert!(len <= 32);
        if len == 0 {
            return;
        }
        if T::GROUP_RUNS && T::GROUP_TICKS {
            let empty = crate::TickRun {
                controls: curve[0],
                len: 0,
                changed: false,
            };
            // A complete group produces four cabinet returns from eight
            // design ticks. Keep the smaller bank for long control vectors.
            let runs: &mut [_] = if P::HOST_MIX {
                &mut [empty; 8]
            } else {
                &mut [empty; 4]
            };
            let mut pending = 0;
            let mut first = 0;
            return convert_slice::<32, TICKS, N, R, HZ, P, WET, DRY, true>(
                &mut self.post,
                &mut self.last,
                &mut self.converter,
                curve,
                true,
                [left, right],
                |controls, a, b, changed, range| {
                    runs[pending] = crate::TickRun {
                        controls: *controls,
                        len: range.len(),
                        changed,
                    };
                    pending += 1;
                    let end = range.end;
                    if pending == runs.len() || end == a.len() {
                        self.wet.render_runs(
                            HZ as f64,
                            &runs[..pending],
                            &mut a[first..end],
                            &mut b[first..end],
                        );
                        first = if end == a.len() { 0 } else { end };
                        pending = 0;
                    }
                },
            );
        }
        convert_slice::<32, TICKS, N, R, HZ, P, WET, DRY, true>(
            &mut self.post,
            &mut self.last,
            &mut self.converter,
            curve,
            T::GROUP_TICKS,
            [left, right],
            separate(|controls, a, b, changed| {
                self.wet.render_ticks(HZ as f64, controls, a, b, changed);
            }),
        );
    }
    fn reset(&mut self) {
        self.wet.reset();
        self.converter.reset();
        self.post.clear();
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
            && (rate == HZ as f64
                || (P::NATIVE_ABOVE && rate > HZ as f64)
                || R::use_host_clock(rate))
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
        Self::new(clock, !P::zero_dry::<R>())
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
            separate(|controls, a, _b, changed| {
                self.wet.render_ticks(HZ as f64, controls, a, changed);
            }),
        );
    }
    fn reset(&mut self) {
        self.wet.reset();
        self.converter.reset();
        self.post.clear();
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
    let run_kernel = separate(run_kernel);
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

#[inline]
fn separate<const N: usize>(
    mut render: impl FnMut(&[f32; N], &mut [f64], &mut [f64], bool),
) -> impl FnMut(&[f32; N], &mut [f64], &mut [f64], bool, std::ops::Range<usize>) {
    move |p, a, b, changed, span| render(p, &mut a[span.clone()], &mut b[span], changed)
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
    mut run_kernel: impl FnMut(&[f32; N], &mut [f64], &mut [f64], bool, std::ops::Range<usize>),
) {
    let (delay, offset) = if P::LOOKAHEAD {
        super::alignment::<HZ, 1>(converter.rate())
    } else {
        (0, 0.)
    };
    // Some cores still interpolate coefficients over their callback.
    // The last tick of a control ramp can share a run with held ticks.
    // Commit an edit on its own tick before batching the constant tail.
    let mut render = |controls: &[f32; N], a: &mut [f64], b: &mut [f64], range| {
        let changed = last.as_ref().is_some_and(|old| old != controls);
        *last = Some(*controls);
        run_kernel(controls, a, b, changed, range);
    };
    // Keep the same bounded scratch arrays. At 192 kHz the maximum
    // 16-frame burst is ceil(16 * 192000 / 44100) = 70 design ticks.
    let block = if HZ > 96000 && BLOCK > 1 {
        BLOCK / 2
    } else {
        BLOCK
    };
    for (left, right) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        // At the design rate both queues read the frame being written.
        // Keep the mix and edit boundary, skipping the identity filters.
        if P::HOST_MIX && DRY > 0 && converter.rate() == HZ as f64 {
            let mut dry = [[0.; 3]; BLOCK];
            for i in 0..left.len() {
                let controls = &curve[if DENSE { i } else { 0 }];
                let raw = R::admit([left[i], right[i]]);
                let [x, y] = post.direct::<R>(raw, controls, HZ as f64, false);
                dry[i] = [x, y, post.level(controls, converter.indices())];
                [left[i], right[i]] = R::send(raw);
            }
            if DENSE {
                // Each native automation frame was a distinct render. Pass
                // the same run boundaries to the batched wet processor.
                for (i, p) in curve[..left.len()].iter().enumerate() {
                    render(p, left, right, i..i + 1);
                }
            } else {
                render(&curve[0], left, right, 0..left.len());
            }
            for i in 0..left.len() {
                let [x, y, g] = dry[i];
                [left[i], right[i]] = R::finish([x + left[i] * g, y + right[i] * g]);
            }
            continue;
        }
        if HZ >= 96000 && (P::PLAIN || P::HOST_MIX || P::LOOKAHEAD) && converter.paired() {
            convert_pairs::<N, R, HZ, P, WET, DRY, DENSE, BLOCK>(
                post,
                converter,
                curve,
                group_ticks,
                [left, right],
                &mut render,
            );
            continue;
        }
        let mut a = [0.; TICKS];
        let mut b = [0.; TICKS];
        let mut subtract = [[0.; 2]; TICKS];
        let mut gain = [1.; BLOCK];
        let mut phase = [0.; BLOCK];
        let mut end = [0; BLOCK];
        let mut count = 0;
        let mut start = 0;
        let mut run = curve[0];
        let preview = BLOCK >= 4
            && converter.analyze_down(
                [left, right],
                [&mut a, &mut b],
                &mut phase,
                &mut end,
                |frame| {
                    let raw = R::admit(frame);
                    (raw, R::send(raw))
                },
            );
        if preview && (P::PLAIN || P::HOST_MIX || P::LOOKAHEAD) {
            // At most one design tick per frame. All phase boundaries
            // are known, so replay the mix and controls without advancing
            // a second copy of the analysis clock.
            let n = left.len();
            let ticks = end[n - 1];
            let held = !DENSE
                && converter
                    .uniform_controls()
                    .is_some_and(|p| p.map(f32::to_bits) == curve[0].map(f32::to_bits));
            if !P::zero_dry::<R>() {
                for i in 0..n {
                    let p = &curve[if DENSE { i } else { 0 }];
                    let direct = post.direct::<R>([left[i], right[i]], p, converter.rate(), false);
                    let (dry, indices) = converter.block_dry(i, direct, delay);
                    [left[i], right[i]] = dry;
                    gain[i] = post.level(p, indices);
                }
            }
            if held {
                if !P::SEPARATE && !P::zero_dry::<R>() {
                    for i in 0..ticks {
                        subtract[i] = post.direct::<R>([a[i], b[i]], &curve[0], HZ as f64, true);
                    }
                }
            } else {
                for i in 0..n {
                    if end[i] == count {
                        continue;
                    }
                    let index = i + usize::from(phase[i] == 0.);
                    let p = converter.block_control::<DENSE>(index, curve);
                    if run != *p {
                        if start < count {
                            render(&run, &mut a[..ticks], &mut b[..ticks], start..count);
                        }
                        run = *p;
                        start = count;
                    }
                    if !P::SEPARATE && !P::zero_dry::<R>() {
                        subtract[count] =
                            post.direct::<R>([a[count], b[count]], p, HZ as f64, true);
                    }
                    count += 1;
                    if DENSE && !group_ticks {
                        render(&run, &mut a[..ticks], &mut b[..ticks], start..count);
                        start = count;
                    }
                }
            }
            if start < ticks {
                render(&run, &mut a[..ticks], &mut b[..ticks], start..ticks);
            }
            converter.finish_block::<DENSE>(n, phase[n - 1], curve, held);
        } else {
            let paired = BLOCK >= 4 && left.len() >= 4 && converter.paired();
            let mut ready = None;
            for i in 0..left.len() {
                if paired && i.is_multiple_of(4) {
                    ready = (i + 4 <= left.len()).then(|| {
                        converter.midpoints::<4>(0, 4, |j| {
                            R::send(R::admit([left[i + j], right[i + j]]))
                        })
                    });
                }
                let (l, r) = (&mut left[i], &mut right[i]);
                let params = if DENSE { &curve[i] } else { &curve[0] };
                let raw = if preview {
                    [*l, *r]
                } else {
                    R::admit([*l, *r])
                };
                // A per-bank control can require the tick loop even at
                // unity rate. There is no resampling to compensate then.
                let split = !P::PER_TICK || converter.rate() != HZ as f64;
                let direct = if split {
                    post.direct::<R>(raw, params, converter.rate(), false)
                } else {
                    [0.; 2]
                };
                let direct = (!P::zero_dry::<R>()).then_some(direct);
                let mut tick = if preview {
                    converter.receive(phase[i], direct, *params);
                    (end[i] != count).then(|| ([a[count], b[count]], converter.parameters()))
                } else {
                    converter.capture_ready(
                        R::send(raw),
                        direct,
                        *params,
                        ready.as_ref().map(|frames| frames[i % 4]),
                    )
                };
                while let Some((frame, controls)) = tick {
                    let controls = post.controls(controls, converter.input_at_tick(frame));
                    if run != controls {
                        if start < count {
                            render(&run, &mut a[..], &mut b[..], start..count);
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
                    if HZ <= 44100 || preview {
                        break;
                    }
                    tick = converter.next();
                }
                if DENSE && !group_ticks && start < count {
                    render(&run, &mut a[..], &mut b[..], start..count);
                    start = count;
                }
                [*l, *r] = if P::zero_dry::<R>() {
                    [0.; 2]
                } else {
                    converter.delayed_direct(delay)
                };
                gain[i] = post.level(params, converter.indices());
                phase[i] = converter.phase();
                end[i] = count;
            }
            if start < count {
                render(&run, &mut a[..count], &mut b[..count], start..count);
            }
        }
        let mut pushed = 0;
        let mut index = 0;
        // The final tick of each group is the common read head. Earlier
        // lanes use their own phase and a lag measured in design ticks.
        let lanes = if BLOCK >= 4 {
            converter.return_lanes(offset)
        } else {
            0
        };
        if lanes != 0 {
            while index + 4 <= left.len() {
                let size = if lanes == 8 && index + 8 <= left.len() {
                    8
                } else {
                    4
                };
                let last = end[index + size - 1];
                while pushed < last {
                    let [dl, dr] = subtract[pushed];
                    converter.push([a[pushed] - dl, b[pushed] - dr]);
                    pushed += 1;
                }
                let at = |j: usize| phase[index + j];
                let delay = |j: usize| last - end[index + j];
                let output = |(j, [x, y]): (usize, [f64; 2])| {
                    let i = index + j;
                    let [dl, dr] = if P::zero_dry::<R>() {
                        [0.; 2]
                    } else {
                        [left[i], right[i]]
                    };
                    [left[i], right[i]] = R::finish([dl + x * gain[i], dr + y * gain[i]]);
                };
                if size == 8 {
                    let wet = converter.reconstruct_group::<8>(
                        std::array::from_fn(at),
                        std::array::from_fn(delay),
                        offset,
                    );
                    wet.into_iter().enumerate().for_each(output);
                } else {
                    let wet = converter.reconstruct_group::<4>(
                        std::array::from_fn(at),
                        std::array::from_fn(delay),
                        offset,
                    );
                    wet.into_iter().enumerate().for_each(output);
                }
                index += size;
            }
        }
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate().skip(index) {
            while pushed < end[i] {
                let [dl, dr] = subtract[pushed];
                converter.push([a[pushed] - dl, b[pushed] - dr]);
                pushed += 1;
            }
            let [x, y] = converter.reconstruct(phase[i], offset);
            let [dl, dr] = if P::zero_dry::<R>() {
                [0.; 2]
            } else {
                [*l, *r]
            };
            [*l, *r] = R::finish([dl + x * gain[i], dr + y * gain[i]]);
        }
    }
}

// Once the pre-roll has finished, a 2:1 design clock always produces
// a midpoint followed by an exact center. These routes keep host and
// design state independent, so the dry and wet passes can run in blocks.
#[inline]
fn convert_pairs<
    const N: usize,
    R: Direct<N>,
    const HZ: usize,
    P: Routing<N>,
    const WET: usize,
    const DRY: usize,
    const DENSE: bool,
    const MAX: usize,
>(
    post: &mut P,
    converter: &mut Bridge<[f32; N], HZ, WET, DRY>,
    curve: &[[f32; N]],
    group_ticks: bool,
    [left, right]: [&mut [f64]; 2],
    render: &mut impl FnMut(&[f32; N], &mut [f64], &mut [f64], std::ops::Range<usize>),
) {
    // One design tick at 2:1 lasts half a host frame. Delay
    // the dry branch by one frame and the wet by the remaining tick.
    let delay = usize::from(P::LOOKAHEAD);
    let n = left.len();
    let mut a = [[0.; 2]; MAX];
    let mut b = [[0.; 2]; MAX];
    let mut subtract = [[[0.; 2]; 2]; MAX];
    let mut gain = [1.; MAX];
    let a = a[..n].as_flattened_mut();
    let b = b[..n].as_flattened_mut();
    let subtract = subtract[..n].as_flattened_mut();
    converter.analyze_pairs(|i| R::send(R::admit([left[i], right[i]])), a, b);
    if !P::zero_dry::<R>() {
        for i in 0..n {
            let raw = R::admit([left[i], right[i]]);
            let p = &curve[if DENSE { i } else { 0 }];
            let direct = post.direct::<R>(raw, p, converter.rate(), false);
            let (dry, indices) = converter.block_dry(i, direct, delay);
            [left[i], right[i]] = dry;
            gain[i] = post.level(p, indices);
        }
    }
    let held = !DENSE
        && converter
            .uniform_controls()
            .is_some_and(|p| p.map(f32::to_bits) == curve[0].map(f32::to_bits));
    if held {
        if !P::SEPARATE && !P::zero_dry::<R>() {
            for i in 0..2 * n {
                subtract[i] = post.direct::<R>([a[i], b[i]], &curve[0], HZ as f64, true);
            }
        }
        render(&curve[0], a, b, 0..2 * n);
    } else {
        // The integral tick and the next midpoint share controls.
        // Keep the first and last half-pairs and split dense runs
        // on host boundaries when the kernel requires it.
        let mut run = &curve[0];
        let mut start = 0;
        for i in 0..=n {
            let tick = (2 * i).saturating_sub(1);
            let controls = converter.block_control::<DENSE>(i, curve);
            if run != controls {
                if start < tick {
                    render(run, a, b, start..tick);
                    start = tick;
                }
                run = controls;
            }
            if !P::SEPARATE && !P::zero_dry::<R>() {
                for t in tick..(2 * i + 1).min(2 * n) {
                    subtract[t] = post.direct::<R>([a[t], b[t]], controls, HZ as f64, true);
                }
            }
            if DENSE && !group_ticks && i > 0 {
                render(run, a, b, start..2 * i);
                start = 2 * i;
            }
        }
        if start < 2 * n {
            render(run, a, b, start..2 * n);
        }
    }
    converter.finish_block::<DENSE>(n, 0., curve, held);
    // All returns land on the same phase at even tick lags.
    let sample = |i: usize| {
        let [x, y] = subtract[i];
        [a[i] - x, b[i] - y]
    };
    // Keep the add to +0 even on the wet-only path for signed silence.
    let mut mix = |i: usize, [x, y]: [f64; 2]| {
        let [dl, dr] = if P::zero_dry::<R>() {
            [0.; 2]
        } else {
            [left[i], right[i]]
        };
        [left[i], right[i]] = R::finish([dl + x * gain[i], dr + y * gain[i]]);
    };
    let mut first = 0;
    if n == 1 {
        let wet = converter.reconstruct_pairs::<1>(1, P::LOOKAHEAD, sample);
        mix(0, wet[0]);
        return;
    }
    while first + 8 <= n {
        let wet = converter.reconstruct_pairs::<8>(8, P::LOOKAHEAD, |j| sample(first * 2 + j));
        for (i, frame) in wet.into_iter().enumerate() {
            mix(i + first, frame);
        }
        first += 8;
    }
    if first < n {
        let rem = n - first;
        if rem <= 4 {
            let wet =
                converter.reconstruct_pairs::<4>(rem, P::LOOKAHEAD, |j| sample(first * 2 + j));
            for (i, frame) in wet.into_iter().take(rem).enumerate() {
                mix(i + first, frame);
            }
        } else {
            let wet =
                converter.reconstruct_pairs::<8>(rem, P::LOOKAHEAD, |j| sample(first * 2 + j));
            for (i, frame) in wet.into_iter().take(rem).enumerate() {
                mix(i + first, frame);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resample::latency;

    #[test]
    fn prepared_mix_delays_follow_the_full_ring_through_wrap_and_reset() {
        fn check<P: Routing<2>>(rate: f64) {
            let delay = latency::<44100>(rate) as usize;
            let capacity = super::super::parallel::capacity::<44100>(false, rate);
            let mut prepared = P::prepared(capacity);
            for _ in 0..2 {
                let mut reference = P::default();
                for i in 0..(2 * HOST + 3) {
                    let p = [0., ((i * 37) % 99) as f32 / 100.];
                    let positions = (i & (HOST - 1), i.wrapping_sub(delay) & (HOST - 1));
                    let process = |route: &mut P| {
                        let dry = route.direct::<Linear<1>>([0.5, -0.5], &p, rate, false);
                        (dry.map(f64::to_bits), route.level(&p, positions).to_bits())
                    };
                    assert_eq!(process(&mut prepared), process(&mut reference));
                }
                prepared.clear();
            }
        }
        for rate in [44100., 47952.048, 48000., 96000., 192000.] {
            check::<Blend<1>>(rate);
            check::<Levels<Linear<1>>>(rate);
        }
    }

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
            for step in [2, 3, 4, 5, 6, 7, 8, 9, 15, 16, 31, 32] {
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

    #[test]
    fn native_cabinet_groups_keep_every_control_edit_and_mix() {
        #[derive(Default)]
        struct Probe(f64);
        impl Kernel<2> for Probe {
            const GROUP_TICKS: bool = true;
            const GROUP_RUNS: bool = true;
            fn render(
                &mut self,
                precision: Precision,
                _: f64,
                p: &[f32; 2],
                a: &mut [f64],
                b: &mut [f64],
            ) {
                assert!(!precision.is_single());
                assert_eq!(a.len(), 1);
                self.0 = self.0 * 0.875 + f64::from(p[0]);
                a[0] *= self.0;
                b[0] -= self.0;
            }
        }
        type Path = Return<Probe, 2, 1, false, 96000>;
        assert!(Path::accepts_curve(96000.));
        let mut grouped = Path::default();
        let mut scalar = Path::default();
        for len in [1, 7, 8, 9, 0, 31, 32, 17, 2] {
            let curve: [[f32; 2]; 32] =
                std::array::from_fn(|i| [i as f32 / 32., (i % 7) as f32 / 6.]);
            let mut a: [f64; 32] = std::array::from_fn(|i| (i as f64 * 0.12).sin());
            let mut b = a.map(|x| -x);
            let (mut l, mut r) = (a, b);
            grouped.render_curve(
                Precision::Single,
                96000.,
                &curve[..len],
                &mut a[..len],
                &mut b[..len],
            );
            for i in 0..len {
                scalar.render(
                    Precision::Single,
                    96000.,
                    &curve[i],
                    &mut l[i..=i],
                    &mut r[i..=i],
                );
            }
            assert_eq!(a.map(f64::to_bits), l.map(f64::to_bits));
            assert_eq!(b.map(f64::to_bits), r.map(f64::to_bits));
        }
    }

    #[test]
    fn batched_controls_keep_run_boundaries_and_the_output_ceiling() {
        // Make any change to the original edit grouping observable,
        // even when the first part of a block repeats an older setting.
        #[derive(Default)]
        struct Probe<const GROUP: bool>;
        impl<const GROUP: bool> Kernel<2> for Probe<GROUP> {
            const GROUP_TICKS: bool = GROUP;
            const GROUP_RUNS: bool = GROUP;
            fn render_ticks(
                &mut self,
                _: f64,
                p: &[f32; 2],
                a: &mut [f64],
                b: &mut [f64],
                changed: bool,
            ) {
                let scale = if changed { -1. } else { 1. } / a.len() as f64;
                for x in a.iter_mut().chain(b) {
                    *x = *x * scale + f64::from(p[0]) + f64::from(p[1]).copysign(f64::from(p[0]));
                }
            }
            fn render(&mut self, _: Precision, _: f64, _: &[f32; 2], _: &mut [f64], _: &mut [f64]) {
                panic!("the converter must call render_ticks");
            }
        }
        // Same transfer on both paths. One explicitly retains the
        // ordinary dry queue and the general tick-by-tick dispatch.
        #[derive(Default)]
        struct Ceiling<const OMIT: bool>;
        impl<const OMIT: bool> Direct<2> for Ceiling<OMIT> {
            const ZERO_DRY: bool = OMIT;
            fn direct(_: [f64; 2], _: &[f32; 2]) -> [f64; 2] {
                [0.; 2]
            }
            fn finish(output: [f64; 2]) -> [f64; 2] {
                output.map(|x| x.clamp(-0.75, 0.75))
            }
        }

        fn check<const GROUP: bool>(rate: f64) {
            #[derive(Default)]
            struct General;
            impl Routing<2> for General {}
            let clock = crate::Preparation::new(rate);
            let mut fast = Calibrated::<Probe<GROUP>, 2, Ceiling<true>, 96000>::prepared(clock);
            let mut ordinary =
                Calibrated::<Probe<GROUP>, 2, Ceiling<false>, 96000, General>::prepared(clock);
            for pass in 0..2 {
                fast.reset();
                ordinary.reset();
                for (i, n) in [
                    0, 24, 1, 4, 32, 32, 19, 32, 12, 3, 28, 24, 32, 32, 32, 32, 32, 4, 1, 19, 2, 3,
                    4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 25, 26, 27, 28, 29, 30, 31, 32,
                ]
                .into_iter()
                .enumerate()
                {
                    if i == 5 {
                        fast.prime([0.2, 0.3]);
                        ordinary.prime([0.2, 0.3]);
                    }
                    let curve: [[f32; 2]; 32] = std::array::from_fn(|j| {
                        // Reuse the complete history, then change only the
                        // sign bit on the held control before a dense edit.
                        if (12..=16).contains(&i) {
                            return [if i < 15 { -0. } else { 0. }, 0.4];
                        }
                        let k = (i + j + pass) % 9;
                        [
                            if k < 3 {
                                -0.
                            } else if k < 5 {
                                0.
                            } else {
                                k as f32 / 9.
                            },
                            0.4,
                        ]
                    });
                    let mut a: [f64; 32] = std::array::from_fn(|j| ((i + j) as f64 * 1.7).sin());
                    let mut b = a.map(|x| x * x - 0.8);
                    let (mut x, mut y) = (a, b);
                    if i % 3 == 1 || (12..=16).contains(&i) {
                        fast.render(Precision::Double, rate, &curve[0], &mut a[..n], &mut b[..n]);
                        ordinary.render(
                            Precision::Double,
                            rate,
                            &curve[0],
                            &mut x[..n],
                            &mut y[..n],
                        );
                    } else {
                        fast.render_curve(
                            Precision::Double,
                            rate,
                            &curve[..n],
                            &mut a[..n],
                            &mut b[..n],
                        );
                        ordinary.render_curve(
                            Precision::Double,
                            rate,
                            &curve[..n],
                            &mut x[..n],
                            &mut y[..n],
                        );
                    }
                    assert_eq!(a.map(f64::to_bits), x.map(f64::to_bits));
                    assert_eq!(b.map(f64::to_bits), y.map(f64::to_bits));
                }
            }
        }
        // Exercise exact pairs, nonintegral runs and decimation,
        // including blocks with no design tick and partial runs.
        for rate in [48000., 44100., 88200., 132300., 176400., 192000.] {
            check::<false>(rate);
            check::<true>(rate);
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
