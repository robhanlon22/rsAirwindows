//! Shared sample clocks, interpolation and quantization for the DeRez family.

use crate::{
    ramp::{Control, Crossfade, Switch},
    resample::Routing,
    stages::{DampedIdle, Resume},
};
use std::array;

const MIN_STEP: f64 = 0.0005;

fn target_step(resolution: f32) -> f64 {
    (1.0 - f64::from(resolution)).powf(3.0) / 3.0
}

fn follow(step: &mut f64, target: f64, chase: f64) {
    *step += (target - *step) * chase;
    if *step < f64::MIN_POSITIVE {
        *step = 0.;
    }
}

/// Even a tiny filter sidelobe can round away from zero by a whole step.
/// Mirror the quantizer envelope during analysis, which runs ahead of
/// the batched kernel. It can remain active after Resolution reaches one.
#[derive(Debug, Default)]
pub struct Capture<P> {
    step: f64,
    mix: P,
}

impl<const N: usize, P: Routing<N>> Routing<N> for Capture<P> {
    const SEPARATE: bool = P::SEPARATE;
    fn prepared(len: usize) -> Self {
        Self {
            step: 0.,
            mix: P::prepared(len),
        }
    }
    fn clear(&mut self) {
        self.step = 0.;
        self.mix.clear();
    }

    fn native(&mut self, controls: &[f32; N], frames: usize) {
        let target = target_step(controls[1]);
        for _ in 0..frames {
            follow(&mut self.step, target, 0.001);
        }
    }

    fn analyzed(
        &mut self,
        input: [f64; 2],
        controls: &[f32; N],
        silent: impl FnOnce() -> [bool; 2],
    ) -> [f64; 2] {
        follow(&mut self.step, target_step(controls[1]), 0.001);
        if self.step <= MIN_STEP {
            return input;
        }
        let gap = silent();
        array::from_fn(|ch| {
            if gap[ch] && input[ch].abs() < self.step {
                0.
            } else {
                input[ch]
            }
        })
    }

    fn level(&mut self, controls: &[f32; N], indices: (usize, usize)) -> f64 {
        self.mix.level(controls, indices)
    }
}

/// The two capture modes use the same scale. The biased mode adds
/// half a step *after* scaling, so its offset also depends on the bit depth.
#[derive(Debug, Clone, Copy)]
pub struct Quantizer {
    scale: f64,
    bias: f64,
}

impl Quantizer {
    #[inline]
    pub fn new(bits: f64) -> Self {
        Self {
            scale: 2.0_f64.powf(bits),
            bias: 0.0,
        }
    }

    #[inline]
    pub fn biased(bits: f64) -> Self {
        let mut q = Self::new(bits);
        q.bias = 0.5 / q.scale;
        q
    }

    #[inline]
    pub fn quantize(self, x: f64) -> f64 {
        (x * self.scale + self.bias).floor() / self.scale
    }
}

/// DeRez3 and DeBez each interpolate three captured points, then
/// scale the sum differently. New samples enter at index zero.
#[inline]
pub fn quadratic_sum([newest, middle, oldest]: [f64; 3], phase: f64) -> f64 {
    let early = oldest * (1.0 - phase) + middle * phase;
    let late = middle * (1.0 - phase) + newest * phase;
    middle + early * (1.0 - phase) + late * phase
}

#[derive(Debug)]
pub struct Settings {
    rate: f64,
    step: f64,
    elapsed: f64,
    chase: f64,
}

impl Settings {
    pub fn new(rate: f32, resolution: f32, sample_rate: f64) -> Self {
        let elapsed = 44100. / sample_rate;
        Self {
            rate: (f64::from(rate).powf(3.0) + 0.0005).min(1.0),
            step: target_step(resolution),
            elapsed,
            chase: if elapsed == 1. {
                0.001
            } else {
                -(0.999_f64.ln() * elapsed).exp_m1()
            },
        }
    }
}

#[derive(Debug)]
struct Edge {
    before: [f64; 2],
    age: f64,
    soften: f64,
}

impl Default for Edge {
    fn default() -> Self {
        Self {
            before: [0.; 2],
            age: 2.,
            soften: 1.,
        }
    }
}

impl Edge {
    fn remaining(&self) -> f64 {
        if self.age < 1. {
            1. - self.age * self.soften
        } else {
            (2. - self.age) * (1. - self.soften)
        }
    }

    fn dry(&self) -> f64 {
        1. - (self.age - 1.).abs()
    }
}

#[derive(Debug, Default)]
pub struct Reducer {
    previous_input: [f64; 2],
    held: [f64; 2],
    edges: [Edge; 2],
    position: f64,
    rate: f64,
    step: f64,
}

impl Reducer {
    pub fn previous_input(&self) -> [f64; 2] {
        self.previous_input
    }

    /// DeRez2 inserts a dry sample at a transition. A crossing between
    /// samples shares it across the neighbouring frames.
    pub fn transition(&self) -> f64 {
        (self.edges[0].dry() + self.edges[1].dry()).min(1.)
    }

    pub fn sample_and_hold(&mut self, input: [f64; 2], target: &Settings) -> [f64; 2] {
        // Sum the original 0.999 chase over a fractional 44.1 kHz tick.
        // Over one whole tick this advances by the *new* capture rate.
        let change = (target.rate - self.rate) * target.chase;
        let increment = target.rate * target.elapsed - 999. * change;
        self.rate += change;
        follow(&mut self.step, target.step, target.chase);
        self.position += increment;
        let previous = std::mem::replace(&mut self.previous_input, input);
        for edge in &mut self.edges {
            edge.age = (edge.age + target.elapsed).min(2.);
        }
        if self.position >= 1.0 {
            self.position -= 1.0;
            // Residual phase is in cycles, not samples. Normalize by this
            // frame's advance before interpolating the captured input.
            let after = (self.position / increment).min(1.);
            self.edges.swap(0, 1);
            self.edges[0] = Edge {
                before: self.held,
                age: after * target.elapsed,
                soften: (1. + self.rate) * 0.5,
            };
            self.held = array::from_fn(|ch| previous[ch] * after + input[ch] * (1. - after));
        }
        // Interpolate the two-sample softened step in reference time.
        // At most two such steps overlap, even at maximum capture rate.
        let [latest, prior] = &self.edges;
        let a = latest.remaining();
        if a == 0. {
            return self.held;
        }
        let b = prior.remaining().min(a);
        array::from_fn(|ch| {
            self.held[ch] * (1. - a) + latest.before[ch] * (a - b) + prior.before[ch] * b
        })
    }

    pub fn quantize(&self, frame: [f64; 2]) -> [f64; 2] {
        if self.step <= MIN_STEP {
            return frame;
        }
        frame.map(|x| round_away(x, self.step) * (1.0 - self.step) * crate::quantize::excitation(x))
    }
}

pub fn round_away(sample: f64, step: f64) -> f64 {
    // Keep the original subtraction rounding through at least ±2.048 at
    // every active DeRez resolution, including on overloaded signals.
    round_away_with_limit::<4096>(sample, step)
}

pub fn round_away_with_limit<const MAX_BINS: u32>(sample: f64, step: f64) -> f64 {
    const EXPONENT: u64 = 0x7ff << 52;
    let magnitude = sample.abs();
    // At extreme levels a direct subtraction can round back to its input.
    let mut offset = if magnitude > step * f64::from(MAX_BINS) {
        magnitude % step
    } else {
        magnitude
    };

    // Within one exponent the spacing of f64 values is constant. Take
    // one real step first (a halfway result rounds to an even mantissa),
    // then skip equal rounded steps down to the next power of two. Never
    // skip across it, since the rounding changes there.
    for _ in 0..MAX_BINS.ilog2() {
        if offset <= 32.0 * step {
            break;
        }
        offset -= step;
        let boundary = f64::from_bits(offset.to_bits() & EXPONENT);
        let stride = offset - (offset - step);
        // Leave the last stride to a real subtraction. Rounding at the
        // boundary itself can land one representable value below it.
        let count = (((offset - boundary) / stride).ceil() - 1.0).max(0.0);
        offset -= count * stride;
    }
    // Direct subtraction is cheaper for the last few steps. Preserve an
    // extra step when rounding leaves a tiny positive residual.
    for _ in 0..=MAX_BINS {
        if offset <= 0.0 {
            break;
        }
        offset -= step;
    }
    (magnitude - offset).copysign(sample)
}

// DeRez4 and DeRez5 bracket their interpolators with two independent
// quadratic filter stages. Bright halves the input only on the first pass.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    pub step: f64,
    pub trim: f64,
}
impl Clock {
    pub fn new(frequency: f64) -> Self {
        // Cycles per design sample. Moving a knob must not discard
        // a fraction of a period or change gain by a whole division.
        let step = if frequency == 0. {
            0.
        } else {
            frequency.max(1. / 999999.)
        };
        Self {
            step,
            trim: 1. / (1. + step),
        }
    }
}

#[derive(Debug)]
pub struct Tone {
    bright: usize,
    bass: Clock,
    bass_level: f64,
}
impl Tone {
    /// Aligned native contribution before capture and output gain.
    pub fn direct(&self) -> f64 {
        if self.bright == 0 {
            1. - self.bass_level
        } else {
            0.
        }
    }

    pub fn new(bright: f32, bass: f32) -> Self {
        let period = (1.0 - f64::from(bright).powf(2.0)) * 4.0;
        // The highest active brightness is a one-frame period. Keep
        // tracking it across the bypass so a return never plays old audio.
        let bright = if period > 1. { period as usize } else { 0 };
        let bass_level = crate::ramp::engagement(f64::from(bass));
        let bass = Clock::new(f64::from(bass).powf(4.0) * 0.25);
        Self {
            bright,
            bass,
            bass_level,
        }
    }
}

// Each tone control advances one phase for all four copies of its
// filter. Only the accumulated samples differ between passes and sides.
#[derive(Debug, Default, Clone, Copy)]
struct Phase(f64);

struct Tick {
    clock: Clock,
    phase: f64,
    crossed: bool,
    take: f64,
    carry: f64,
}

impl Phase {
    #[inline]
    fn advance(&mut self, clock: &Clock) -> Tick {
        let step = clock.step;
        self.0 += step;
        let crossed = self.0 >= 1.;
        let carry = if crossed {
            self.0 -= 1.;
            self.0
        } else {
            0.
        };
        Tick {
            clock: *clock,
            phase: self.0,
            crossed,
            take: step - carry,
            carry,
        }
    }
}

/// A sample and whether it still carries input from the source. A slow
/// clock can feed audio to the next filter long after the dry input
/// stops. The denormal guard alone must not keep skipped stages active.
#[derive(Debug, Default, Clone, Copy)]
pub struct Signal {
    pub sample: f64,
    live: bool,
}

impl Signal {
    #[must_use]
    pub fn mix(self, wet: Self, amount: f64) -> Self {
        Self {
            sample: self.sample * (1. - amount) + wet.sample * amount,
            live: (self.live && amount < 1.) || (wet.live && amount > 0.),
        }
    }

    fn live_input(sample: f64, raw: f64) -> Self {
        Self {
            sample,
            live: raw.abs() >= crate::noise::DENORMAL_THRESHOLD,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Quadratic {
    sum: f64,
    a: f64,
    b: f64,
    c: f64,
    // One bit per value in the order above, sum in the high bit.
    live: u8,
}

impl Quadratic {
    fn resume(&mut self, change: &Resume, ch: usize) {
        if let Some(gain) = change.gain(ch) {
            for (bit, x) in [&mut self.c, &mut self.b, &mut self.a, &mut self.sum]
                .into_iter()
                .enumerate()
            {
                *x = crate::noise::flush_tiny(*x * gain);
                if *x == 0.0 {
                    self.live &= !(1 << bit);
                }
            }
        }
    }

    // Keep each channel in the same loop so the four filters share
    // the phase calculation. The final Bassis output feeds no more stages.
    #[inline(always)]
    fn filter<const TRACK: bool>(&mut self, input: Signal, tick: &Tick) -> (f64, f64, bool) {
        let step = tick.clock.step;
        self.sum += input.sample * tick.take;
        if TRACK {
            self.live |= u8::from(input.live) << 3;
        }
        if tick.crossed {
            self.c = self.b;
            self.b = self.a;
            self.a = self.sum * (0.5 - step * 0.082);
            self.sum = input.sample * tick.carry;
            if TRACK {
                self.live >>= 1;
                self.live |= u8::from(input.live && tick.carry > 0.) << 3;
            }
        }
        let x = tick.phase;
        // At the crossing the newest value has zero weight.
        let mask = if x == 0. { 0b011 } else { 0b111 };
        (
            self.b + self.c * (1.0 - x) * (1.0 - x),
            self.b * 2.0 * (1.0 - x) * x + self.a * x * x,
            self.live & mask != 0,
        )
    }
}

#[derive(Debug, Default, Clone)]
struct Bright {
    phase: Phase,
    pre: [Quadratic; 2],
    post: [Quadratic; 2],
}

impl Bright {
    fn tick(&mut self, period: usize) -> (Tick, bool) {
        let clock = Clock::new(1. / period.max(1) as f64);
        (self.phase.advance(&clock), period > 0)
    }

    fn process<const PRE: bool>(
        &mut self,
        input: [Signal; 2],
        (tick, enabled): &(Tick, bool),
    ) -> [Signal; 2] {
        let filters = if PRE { &mut self.pre } else { &mut self.post };
        array::from_fn(|ch| {
            let mut source = input[ch];
            if PRE {
                source.sample *= 0.5;
            }
            let (a, b, live) = filters[ch].filter::<true>(source, tick);
            if *enabled {
                Signal {
                    sample: (a + b) / tick.clock.trim,
                    live,
                }
            } else {
                input[ch]
            }
        })
    }
}

/// Keep a single copy at the instant a clock is switched off.
/// Render its outgoing audio using the live state. Reversing the
/// edit keeps that state, reaching silence restores the paused copy.
#[derive(Debug, Default)]
struct Pause<T>(Option<T>);

impl<T: Copy> Pause<T> {
    #[inline]
    fn update(&mut self, enabled: bool, level: f64, state: &mut T) {
        if enabled {
            self.0 = None;
        } else if level > 0. {
            if self.0.is_none() {
                self.0 = Some(*state);
            }
        } else if let Some(saved) = self.0.take() {
            *state = saved;
        }
    }
}

#[derive(Debug, Default)]
struct Filters {
    bass: [Quadratic; 2],
    paused: Pause<[Quadratic; 2]>,
    bass_idle: DampedIdle,
}

#[inline]
fn skipped(idle: &mut DampedIdle, quiet: [bool; 2], input: [Signal; 2]) {
    if quiet != [false; 2] {
        idle.record_quiet(array::from_fn(|ch| {
            usize::from(quiet[ch] && !input[ch].live)
        }));
    }
}

struct ToneFrame {
    bright: (Tick, bool),
    other: Option<((Tick, bool), f64)>,
    bass: Option<Tick>,
    bass_mix: f64,
    bass_active: bool,
}

impl Filters {
    fn prepare(&mut self, tone: &Tone, frames: usize) -> bool {
        let bass = self.bass_idle.advance(tone.bass.step > 0., frames, [0; 2]);
        for ch in 0..2 {
            self.bass[ch].resume(&bass, ch);
        }
        bass == Resume::Reset
    }

    // The first Bright filter halves its input. The unfiltered part
    // must retain the original level even during a partial bypass.
    #[inline(always)]
    fn process<const PRE: bool>(
        &mut self,
        input: [Signal; 2],
        bright: &mut [Bright; 2],
        tone: &ToneFrame,
        quiet: [bool; 2],
    ) -> [Signal; 2] {
        let mut frame = bright[0].process::<PRE>(input, &tone.bright);
        if let Some((second, mix)) = &tone.other {
            let other = bright[1].process::<PRE>(input, second);
            for (a, b) in frame.iter_mut().zip(other) {
                a.sample += (b.sample - a.sample) * mix;
                a.live |= b.live;
            }
        }
        if !tone.bass_active {
            skipped(&mut self.bass_idle, quiet, frame);
        }
        self.paused
            .update(tone.bass_active, tone.bass_mix, &mut self.bass);
        if let Some(bass) = &tone.bass {
            for (x, filter) in frame.iter_mut().zip(&mut self.bass) {
                let (a, b, live) = filter.filter::<PRE>(*x, bass);
                let wet = (x.sample - a * 0.5 - b * 0.5) / bass.clock.trim;
                x.sample = if tone.bass_mix == 1. {
                    wet
                } else {
                    x.sample + (wet - x.sample) * tone.bass_mix
                };
                x.live |= live;
            }
        }
        frame
    }
}

/// Both models share the tone clocks across channels and passes.
/// The middle stage can take a different path on each side.
#[derive(Debug, Default)]
pub struct Stereo<T> {
    bright: [Bright; 2],
    bright_mix: Crossfade<usize>,
    bass_mix: Switch,
    bass_speed: Control,
    bass: Phase,
    bass_pause: Pause<Phase>,
    pre: Filters,
    post: Filters,
    channels: [(Interpolator, T); 2],
    paused: Pause<[(Interpolator, T); 2]>,
    capture: Switch,
    reducer_idle: DampedIdle,
    target: f64,
}

impl<T: Default + Copy> Stereo<T> {
    /// Only disabled stages release samples. A slow active clock can
    /// legitimately hold one capture for much longer than the bypass.
    pub fn prepare(&mut self, tone: &Tone, reducing: bool, frames: usize) {
        self.prepare_with(tone, f64::from(reducing), frames, |clock, _| {
            *clock = T::default();
        });
    }

    /// Adaptive intervals can expire independently of a detector
    /// that keeps following the input during bypass.
    pub fn prepare_with(
        &mut self,
        tone: &Tone,
        target: f64,
        frames: usize,
        restart: impl Fn(&mut T, &mut Interpolator),
    ) {
        self.target = target;
        let reset = self.pre.prepare(tone, frames);
        self.post.prepare(tone, frames);
        if reset {
            self.bass = Phase::default();
        }
        let capture = self.reducer_idle.advance(target > 0., frames, [0; 2]);
        for (ch, (points, clock)) in self.channels.iter_mut().enumerate() {
            if points.resume(&capture, ch) {
                restart(clock, points);
            }
        }
    }

    /// At exact bypass keep the old speed throughout the fade. A
    /// nearby setting also holds it until the quiet path can retune.
    pub fn retune(&self) -> bool {
        self.target > 0. && !self.capture.fading_out(self.target)
    }

    /// Process one frame. Observe the raw input before the denormal
    /// guard and use the quiet flags from [`crate::stages::StereoSilence::visit`].
    /// Each model supplies its own clock between the filters.
    #[inline]
    pub fn process(
        &mut self,
        raw: [f64; 2],
        quiet: [bool; 2],
        input: [f64; 2],
        tone: &Tone,
        mut reduce: impl FnMut(usize, &mut Interpolator, &mut T, Signal, f64) -> Signal,
    ) -> [f64; 2] {
        let (a, b, mix) = self
            .bright_mix
            .prepare(tone.bright, 44100., &mut self.bright);
        let bass_active = tone.bass.step > 0.;
        let retune = bass_active && !self.bass_mix.fading_out(tone.bass_level);
        let bass_mix = self.bass_mix.toward(tone.bass_level, 44100.);
        self.bass_pause
            .update(bass_active, bass_mix, &mut self.bass);
        let frame = ToneFrame {
            bright: self.bright[0].tick(a),
            other: (a != b).then(|| (self.bright[1].tick(b), mix)),
            bass: (bass_mix > 0.).then(|| {
                let step = if retune {
                    self.bass_speed.at_rate(tone.bass.step, 44100.)
                } else {
                    self.bass_speed.current().unwrap_or_default()
                };
                self.bass.advance(&Clock::new(step))
            }),
            bass_mix,
            bass_active,
        };
        let input = array::from_fn(|ch| Signal::live_input(input[ch], raw[ch]));
        let filtered = self
            .pre
            .process::<true>(input, &mut self.bright, &frame, quiet);
        let mix = self.capture.toward(self.target, 44100.);
        self.paused
            .update(self.target > 0., mix, &mut self.channels);
        if self.target == 0. {
            skipped(&mut self.reducer_idle, quiet, filtered);
        }
        let reduced = array::from_fn(|ch| {
            let (points, clock) = &mut self.channels[ch];
            if mix == 0. {
                points.last = filtered[ch];
            }
            reduce(ch, points, clock, filtered[ch], mix)
        });
        self.post
            .process::<false>(reduced, &mut self.bright, &frame, quiet)
            .map(|x| x.sample)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Interpolator {
    phase: f64,
    last: Signal,
    previous: Signal,
    current: Signal,
    release: Signal,
    remaining: usize,
    span: usize,
}

impl Interpolator {
    fn resume(&mut self, change: &Resume, ch: usize) -> bool {
        match change {
            Resume::Reset => *self = Self::default(),
            Resume::Release(quiet) if quiet[ch] != 0 => {
                self.last = Signal::default();
                self.previous = Signal::default();
                self.current = Signal::default();
                self.remaining = 0;
            }
            _ => return false,
        }
        true
    }

    /// A capture made on the old, much slower clock can be a whole
    /// waveform away from the new input. Blend across the time lost
    /// on a shorter period, capped at two ms on the design timeline.
    /// Only control changes request this, never natural waveform turns.
    pub fn shorten(&mut self, held: Signal, old: f64, new: f64) {
        if old > 0. && new > old {
            let span = (1. / old - 1. / new).min(88.) as usize;
            if span > self.remaining {
                self.span = span;
                self.remaining = span;
                self.release = held;
            }
        }
    }

    #[inline]
    pub fn transition(&mut self, input: Signal) -> Signal {
        if self.remaining == 0 {
            return input;
        }
        self.remaining -= 1;
        input.mix(self.release, self.remaining as f64 / self.span as f64)
    }

    #[inline]
    pub fn advance(&mut self, input: Signal, step: f64) -> bool {
        let last = std::mem::replace(&mut self.last, input);
        self.phase += step;
        if self.phase < 1. - 1e-12 {
            return false;
        }
        // Repeated additions of 1/n can miss the boundary on either
        // side. A rounding residue must not mark a zero-weight sample
        // as live and keep a bypassed downstream filter charged.
        self.phase = if self.phase <= 1. + 1e-12 {
            0.
        } else {
            self.phase - 1.
        };
        let late = (self.phase / step).min(1.);
        self.previous = self.current;
        self.current = Signal {
            sample: input.sample * (1. - late) + last.sample * late,
            live: input.live || (late > 0. && last.live),
        };
        true
    }

    /// Only the time since the crossing belongs to the new interval.
    pub fn retime(&mut self, old: f64, new: f64) {
        self.phase = self.phase / old * new;
    }

    #[inline]
    pub fn interpolate(&self, width: f64, rate: f64) -> Signal {
        // Square keeps the previous point up to the last design frame.
        let edge = (1. - (1. - self.phase) / rate).max(0.);
        let weight = self.phase * width + edge * (1. - width);
        Signal {
            sample: self.previous.sample + (self.current.sample - self.previous.sample) * weight,
            live: self.previous.live | (self.current.live & (weight > 0.)),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bypass_releases_only_the_expired_side_and_preserves_phase() {
        let live = Signal::live_input(1e-20, 1e-20);
        let mut points = Interpolator::default();
        assert!(points.advance(live, 1.));
        assert!(!points.advance(live, 0.25));
        let release = Resume::Release([0, 1]);
        assert!(!points.resume(&release, 0));
        let before = points.interpolate(1., 0.25);
        assert_eq!(before.sample, 0.25e-20);
        assert!(before.live);
        assert!(!points.interpolate(0., 0.25).live);
        assert!(points.resume(&release, 1));
        assert_eq!(points.interpolate(1., 0.25).sample, 0.);
        assert!(!points.interpolate(1., 0.25).live);
        assert!(points.advance(live, 0.75));
        assert!(!points.interpolate(1., 0.25).live);
    }

    #[test]
    fn the_two_passes_track_their_own_input_on_one_clock_even_in_bypass() {
        let mut filters = Stereo::default();
        let on = Tone::new(0., 0.);
        let off = Tone::new(1., 0.);
        let held = Signal::live_input(0.5, 0.5);
        let render = |filters: &mut Stereo<()>, tone: &Tone, n, quiet| {
            filters.prepare(tone, true, n);
            for _ in 0..n {
                let raw = if quiet { [0.; 2] } else { [0.5; 2] };
                filters.process(raw, [quiet; 2], raw, tone, |_, _, (), _, _| held);
            }
        };
        render(&mut filters, &on, 9, false);
        let phase = filters.bright[0].phase.0;
        let previous = filters.bright[0].pre[0].a;
        assert!(previous > 0. && phase > 0.);
        for gap in [128, 2047, 2048] {
            render(&mut filters, &off, gap, true);
            filters.prepare(&on, true, 1);
            assert_eq!(filters.bright[0].pre[0].a, 0.);
            assert_eq!(filters.bright[0].pre[0].live, 0);
            assert!(filters.bright[0].post[0].a > 0.2);
            assert_ne!(filters.bright[0].post[0].live, 0);
            // Both paths keep the same fractional progress through
            // the switch to a one-tick interval and back.
            assert_eq!(filters.bright[0].phase.0, phase);
        }
    }

    #[test]
    fn the_half_step_bias_is_applied_after_scaling() {
        let plain = Quantizer::new(1.);
        let biased = Quantizer::biased(1.);
        assert_eq!(plain.quantize(0.375), 0.);
        assert_eq!(biased.quantize(0.375), 0.5);
        assert_eq!(biased.quantize(0.25), 0.);
        assert_eq!(plain.quantize(-0.125), -0.5);
        assert_eq!(biased.quantize(-0.125), 0.);
    }

    #[test]
    fn full_resolution_clears_the_decaying_step_before_it_stays_subnormal() {
        let mut reducer = Reducer {
            step: f64::MIN_POSITIVE,
            ..Reducer::default()
        };
        let full = Settings::new(1.0, 1.0, 48_000.0);
        reducer.sample_and_hold([0.0; 2], &full);
        assert_eq!(reducer.step, 0.0);

        let nearest = Settings::new(1.0, 1.0_f32.next_down(), 48_000.0);
        reducer.sample_and_hold([0.0; 2], &nearest);
        assert_eq!(reducer.step, nearest.step * nearest.chase);
    }

    #[test]
    fn the_physical_capture_count_and_fraction_survive_rate_and_target_changes() {
        let mut reducer = Reducer::default();
        let mut captures = 0;
        let mut phase = 0.;
        let mut speed = 0.;
        let mut resolution = 0.;
        for (hz, knob) in [
            (44100, 0.25),
            (192000, 1.),
            (48000, 0.625),
            (176400, 0.),
            (88200, 0.5),
            (96000, 0.9),
        ] {
            let target = Settings::new(knob, 1. - knob, f64::from(hz));
            for _ in 0..hz / 100 {
                let before = reducer.position;
                reducer.sample_and_hold([0.; 2], &target);
                captures += i32::from(reducer.position < before);
            }
            // Integrate the unscaled recurrence for the same ten ms.
            for _ in 0..441 {
                speed = (speed * 999. + target.rate) / 1000.;
                resolution = (resolution * 999. + target.step) / 1000.;
                phase += speed;
            }
            assert_eq!(captures, phase.floor() as i32);
            assert!((phase.fract() - reducer.position).abs() < 1e-9);
            assert!((speed - reducer.rate).abs() < 1e-12);
            assert!((resolution - reducer.step).abs() < 1e-12);
        }
    }

    #[test]
    fn quantization_preserves_repeated_subtraction_at_bin_boundaries() {
        // At the transition through 1.0 a skipped final subtraction can
        // leave a positive residual and incorrectly select the next bin.
        let edge = 1.0882352941176467;
        assert_eq!(round_away(edge, 0.02941176470588233), edge);
        assert_eq!(
            round_away(1.5000869545430093, 0.005495461038934252),
            1.500260863629047
        );
        // Five subtractions of 0.2 leave a tiny positive offset, so the
        // reference takes one more step. Direct division would return 1.0.
        for sign in [-1.0, 1.0] {
            assert_eq!(round_away(sign, 0.2), sign * 1.2);
            assert_eq!(
                round_away(sign * 4.096, 0.001),
                sign * 4.096_999_999_999_702
            );
            assert_eq!(round_away(sign * 512.0625, 0.125), sign * 512.125);
        }
    }

    #[test]
    fn skipped_steps_match_individual_subtractions_bit_for_bit() {
        // The last step size produces halfway rounding between 1 and 2.
        let steps = [
            1.0 / 4096.0,
            0.00051,
            0.0016666666666667,
            1.0 / 1024.0 + f64::EPSILON / 2.0,
        ];
        for step in steps {
            for bins in [32, 33, 127, 256, 511, 1024, 1536, 2048, 4095] {
                let edge = f64::from(bins) * step;
                for magnitude in [edge.next_down(), edge, edge.next_up()] {
                    let mut offset = magnitude;
                    while offset > 0.0 {
                        offset -= step;
                    }
                    for sign in [-1.0, 1.0] {
                        let expected = sign * (magnitude - offset);
                        let actual = round_away(sign * magnitude, step);
                        assert_eq!(actual.to_bits(), expected.to_bits(), "{magnitude} / {step}");
                    }
                }
            }
        }
    }

    #[test]
    fn overload_cannot_stall_a_smoothed_quantizer() {
        let mut reducer = Reducer::default();
        let target = Settings::new(1.0, 0.0, 44_100.0);
        let peak = f64::from(f32::MAX);
        let mut output = [0.0; 2];
        for _ in 0..256 {
            let held = reducer.sample_and_hold([peak, -peak], &target);
            output = reducer.quantize(held);
            assert!(output.iter().all(|sample| sample.is_finite()));
        }
        assert!(output[0] > 1.0 && output[1] < -1.0);
        assert_eq!(output[0], -output[1]);
    }
}
