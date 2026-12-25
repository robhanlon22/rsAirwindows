//! Band-limited conversion for a correction that mixes with the original.
//! A different delay in the dry path could turn a boost into a notch.
#[cfg(test)]
use super::WetClock;
use crate::shared::{Cache, Coefficients, Shared};
use std::{f64::consts::PI, sync::Arc};

type Frame = [f64; 2];
const RADIUS: usize = 24;
const DRIVEN_RADIUS: usize = 28;
const PHASES: usize = 1024;
pub(super) const HOST: usize = 256;

/// Two full windows for processors whose output follows a separate
/// host clock, including host-rate dither and noise shaping.
pub fn full_window_latency(rate: f64) -> u32 {
    group_delay::<44100>(rate, RADIUS)
}

/// Round trip on the 44.1 kHz grid with the first tick at time zero.
pub fn parallel_latency(rate: f64) -> u32 {
    latency::<44100>(rate)
}

/// Round trip on the design grid. Both windows span 24 periods of the
/// slower clock on each side. The newest analysis tap is always zero,
/// so the design tick can run one host frame early. No delay at unity.
pub fn latency<const HZ: usize>(rate: f64) -> u32 {
    group_delay::<HZ>(rate, RADIUS).saturating_sub(1)
}

/// The deep cascades need four more periods of stopband support.
pub fn driven_latency(rate: f64) -> u32 {
    group_delay::<44100>(rate, DRIVEN_RADIUS).saturating_sub(1)
}

fn group_delay<const HZ: usize>(rate: f64, radius: usize) -> u32 {
    const {
        assert!(matches!(HZ, 44100 | 48000 | 96000 | 192000));
    }
    if rate == HZ as f64 {
        return 0;
    }
    // On the slower host the radius is already an integer in host samples.
    // Multiplying and dividing by a fractional rate can round it up to 25.
    let half = if rate < HZ as f64 {
        radius
    } else {
        (radius as f64 * rate / HZ as f64).ceil() as usize
    };
    (2 * half.min(HOST / 2 - 2)) as u32
}

#[derive(Debug)]
struct Tables {
    window: Window,
    bank: Option<Bank>,
}

// Entries are weak and empty until activation. Other rates and the
// untimed reference constructor share the same continuous window.
const HOST_RATES: [usize; 7] = [44100, 48000, 88200, 96000, 132300, 176400, 192000];
const CACHE_SLOTS: usize = HOST_RATES.len() + 1;
type TableCache = [Cache<Tables>; CACHE_SLOTS];

// Detectors never reconstruct audio and independent generators never
// read input. Each has a separate cache so simultaneous activations of
// different kinds cannot change which phases are available.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Both,
    Analyze,
    Generate,
}

impl Tables {
    fn shared<const HZ: usize>(
        high_gain: bool,
        clock: crate::Preparation,
        direction: Direction,
    ) -> Arc<Shared<Self>> {
        // Statics in generic functions are shared across instantiations.
        static LEGACY: TableCache = [const { Cache::new() }; CACHE_SLOTS];
        static STUDIO: TableCache = [const { Cache::new() }; CACHE_SLOTS];
        static DOUBLE: TableCache = [const { Cache::new() }; CACHE_SLOTS];
        static QUAD: TableCache = [const { Cache::new() }; CACHE_SLOTS];
        static DRIVEN: TableCache = [const { Cache::new() }; CACHE_SLOTS];
        static DETECTOR: TableCache = [const { Cache::new() }; CACHE_SLOTS];
        static GENERATOR: TableCache = [const { Cache::new() }; CACHE_SLOTS];
        let slot = match HZ {
            44100 if direction == Direction::Analyze => &DETECTOR,
            44100 if direction == Direction::Generate => &GENERATOR,
            44100 if high_gain => &DRIVEN,
            44100 => &LEGACY,
            48000 => &STUDIO,
            96000 => &DOUBLE,
            192000 => &QUAD,
            _ => unreachable!(),
        };
        let rate = clock.0;
        let host = HOST_RATES.iter().position(|&r| r as f64 == rate);
        let key = host.unwrap_or(HOST_RATES.len());
        slot[key].acquire(|| {
            // Integer ratios use just a few phases. Evaluate their grid
            // points directly without building and discarding a full
            // interpolation window. Other ratios reuse many grid points.
            let mut window = if host.is_some_and(|idx| {
                let hz = HOST_RATES[idx];
                hz.is_multiple_of(HZ) || HZ.is_multiple_of(hz)
            }) {
                Window::empty(high_gain)
            } else {
                Window::grid(high_gain, host.is_some())
            };
            let bank = host
                .map(|idx| HOST_RATES[idx])
                .filter(|&hz| hz != HZ)
                .map(|hz| {
                    let bank = Bank::build::<HZ>(&window, hz, direction);
                    window.samples = Coefficients::default();
                    bank
                });
            Self { window, bank }
        })
    }
}

// At low frequencies Creature can amplify an image by 2^33. The
// raised-cosine envelope keeps eight powers of the endpoint zero,
// while the series fits that stopband and Edge's high-frequency skirt.
// See validation/high-gain-window.py for the reproducible design.
fn high_gain_window(y: f64) -> f64 {
    const C: [f64; 14] = [
        1.9933742613811114,
        -1.0187521523220635,
        -0.23960981853013524,
        0.5487308788019278,
        -0.48704514398778537,
        0.31411436489676314,
        -0.15345961685514548,
        0.048218660583258605,
        0.002175068282756522,
        -0.015996216612284536,
        0.012934796073134434,
        -0.006345449534961339,
        0.001958692394567439,
        -0.00029832457114232006,
    ];
    // Clenshaw evaluation of the cosine series during setup.
    let (mut last, mut older) = (0., 0.);
    for &c in C[1..].iter().rev() {
        (last, older) = (2. * y * last - older + c, last);
    }
    let a = (1. + y) * 0.5;
    (C[0] + y * last - older) * (a * a) * (a * a)
}

#[derive(Debug)]
struct Window {
    radius: usize,
    samples: Coefficients,
}

impl Window {
    fn empty(high_gain: bool) -> Self {
        Self {
            radius: if high_gain { DRIVEN_RADIUS } else { RADIUS },
            samples: Coefficients::default(),
        }
    }

    #[cfg(test)]
    fn new(high_gain: bool) -> Self {
        Self::grid(high_gain, false)
    }

    fn grid(high_gain: bool, _temporary: bool) -> Self {
        let mut window = Self::empty(high_gain);
        let samples = (0..=PHASES * window.radius + 1)
            .map(|i| window.sample(i))
            .collect::<Vec<_>>();
        // Only the continuous clock keeps this grid. For a known ratio
        // it is discarded as soon as the phase bank has been built.
        #[cfg(all(target_os = "macos", feature = "process-tables"))]
        if _temporary {
            window.samples = Coefficients::temporary(samples);
            return window;
        }
        window.samples = Coefficients::from(samples);
        window
    }

    fn sample(&self, i: usize) -> f64 {
        if i == 0 {
            return 1.;
        }
        if i >= PHASES * self.radius {
            return 0.;
        }
        let x = PI * i as f64 / PHASES as f64;
        let angle = x / self.radius as f64;
        let gain = if self.radius == DRIVEN_RADIUS {
            high_gain_window(angle.cos())
        } else {
            0.42 + 0.5 * angle.cos() + 0.08 * (2. * angle).cos()
        };
        x.sin() / x * gain
    }

    // Used only during setup. The callback never designs new samples.
    fn prepare(&self, position: f64) -> f64 {
        if self.samples.is_empty() {
            interpolate_gain(self.radius, position, |i| self.sample(i))
        } else {
            coefficient(self, position)
        }
    }
}

pub type Parallel<T> = Bridge<T, 44100, 64>;

/// Size storage for the two complete interpolation windows.
/// Unprepared processors keep the original extent for live rate changes.
pub(super) fn capacity<const HZ: usize>(high_gain: bool, host: f64) -> usize {
    if host == 0. {
        return HOST;
    }
    let delay = group_delay::<HZ>(host, if high_gain { DRIVEN_RADIUS } else { RADIUS }) as usize;
    if delay == 0 {
        1
    } else {
        (delay + 2).next_power_of_two().min(HOST)
    }
}
#[derive(Debug)]
pub(super) struct Circular<T>(Box<[T]>);
impl<T: Copy> Circular<T> {
    pub(super) fn new(v: T, len: usize) -> Self {
        Self(vec![v; len].into_boxed_slice())
    }
    pub(super) fn fill(&mut self, v: T) {
        self.0.fill(v);
    }
}
impl<T> std::ops::Index<usize> for Circular<T> {
    type Output = T;
    #[inline]
    fn index(&self, i: usize) -> &T {
        &self.0[i & (self.0.len() - 1)]
    }
}
impl<T> std::ops::IndexMut<usize> for Circular<T> {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut T {
        let offset = i & (self.0.len() - 1);
        &mut self.0[offset]
    }
}

#[derive(Debug)]
pub struct Bridge<T, const HZ: usize, const WET: usize = 128, const DRY: usize = HOST> {
    source: Analysis<HOST, HZ>,
    dry: Circular<Frame>,
    settings: Circular<Option<T>>,
    uniform: bool,
    initial: Option<T>,
    wet: Synthesis<WET, Box<[Frame]>>,
}

impl<T: Copy, const HZ: usize, const WET: usize, const DRY: usize> Default
    for Bridge<T, HZ, WET, DRY>
{
    fn default() -> Self {
        Self::new(false)
    }
}

impl<T: Copy, const HZ: usize, const WET: usize, const DRY: usize> Bridge<T, HZ, WET, DRY> {
    pub(super) fn new(high_gain: bool) -> Self {
        Self::fixed(high_gain, Default::default())
    }
    pub fn prepared(clock: crate::Preparation) -> Self {
        Self::fixed(false, clock)
    }
    pub(super) fn fixed(high_gain: bool, clock: crate::Preparation) -> Self {
        Self::routed(high_gain, clock, true)
    }

    // Only Calibrated with plain routing can opt out. A public Bridge
    // can always be handed a nonzero dry frame by its caller.
    pub(super) fn routed(high_gain: bool, clock: crate::Preparation, retain_dry: bool) -> Self {
        // At 44.1 kHz the longer window spans 56 ticks. Four host
        // frames add at most three earlier ticks to a grouped return.
        // Higher design clocks may require 128 or 256 ticks instead.
        const {
            assert!(WET.is_power_of_two());
            assert!(DRY == HOST || DRY == 0);
            assert!((DRIVEN_RADIUS * 192000).div_ceil(44100) + 2 <= HOST / 2);
            assert!(WET >= ((2 * RADIUS + 3) * HZ).div_ceil(44100) + 2);
            assert!(2 * DRIVEN_RADIUS + 3 + 2 <= 64);
        }
        // A tick selects the control at the window center or the
        // preceding frame. Include the control written this instant.
        let controls = match clock.rate() {
            None => HOST / 2,
            Some(host) if host == HZ as f64 => 1,
            Some(host) => {
                let radius = if high_gain { DRIVEN_RADIUS } else { RADIUS };
                (group_delay::<HZ>(host, radius) as usize / 2 + 2).next_power_of_two()
            }
        };
        Self {
            source: Analysis::fixed(high_gain, clock, Direction::Both),
            dry: Circular::new(
                [0.; 2],
                if retain_dry {
                    DRY.min(capacity::<HZ>(high_gain, clock.0))
                } else {
                    0
                },
            ),
            settings: Circular::new(None, controls),
            uniform: false,
            initial: None,
            wet: Synthesis::prepared::<HZ>(high_gain, clock),
        }
    }
}

// The dry, wet and control histories only belong to the parallel path.
// Detector-only processors reuse the input clock and coefficient tables.
#[derive(Debug)]
struct Analysis<const N: usize = HOST, const HZ: usize = 44100> {
    tables: Arc<Shared<Tables>>,
    input: Circular<Frame>,
    host: usize,
    rate: f64,
    delay: usize,
    // Both counters fit inside the 256-frame input ring. Advancing
    // the clock changes when a tick runs, never the filter center.
    wait: u8,
    lead: u8,
    phase: f64,
}

impl<const N: usize, const HZ: usize> Default for Analysis<N, HZ> {
    fn default() -> Self {
        Self::new(false)
    }
}

impl<const N: usize, const HZ: usize> Analysis<N, HZ> {
    fn new(high_gain: bool) -> Self {
        Self::fixed(high_gain, Default::default(), Direction::Both)
    }
    fn fixed(high_gain: bool, clock: crate::Preparation, direction: Direction) -> Self {
        Self {
            tables: Tables::shared::<HZ>(high_gain, clock, direction),
            input: Circular::new([0.; 2], N.min(capacity::<HZ>(high_gain, clock.0))),
            host: 0,
            rate: 0.,
            delay: 0,
            lead: 0,
            wait: 0,
            phase: 0.,
        }
    }
}

fn coefficient(window: &Window, position: f64) -> f64 {
    interpolate_gain(window.radius, position, |i| window.samples[i])
}

#[inline]
fn interpolate_gain(radius: usize, position: f64, at: impl Fn(usize) -> f64) -> f64 {
    // A nonzero sinc root must cancel exactly. After an integral
    // phase wrap, a few ulps of error in the window center can otherwise
    // open a silent detector before the impulse that should trigger it.
    let root = position.round();
    if root != 0. && (position - root).abs() <= 64. * f64::EPSILON {
        return 0.;
    }
    let position = position.abs() * PHASES as f64;
    if position >= (PHASES * radius) as f64 {
        return 0.;
    }
    let index = position as usize;
    let fraction = position - index as f64;
    // Four-point Lagrange interpolation removes the phase-table spur
    // that the deep drive cascade can turn into a second audible note.
    // Reflect the even response at zero, and pad beyond the last tap.
    if radius == DRIVEN_RADIUS {
        let a = at(index.abs_diff(1));
        let [b, c, d] = [at(index), at(index + 1), at(index + 2)];
        let curve = (2. - fraction) * (a - 2. * b + c) + (fraction + 1.) * (b - 2. * c + d);
        b + fraction * (c - b) + fraction * (fraction - 1.) * curve / 6.
    } else {
        at(index) + fraction * (at(index + 1) - at(index))
    }
}

// All phases repeat after at most 640 host samples at common rates.
// Cache just those distinct rows, shared between instances. For arbitrary
// host rates evaluate the same kernel without allocating on a rate change.
#[derive(Debug)]
struct Bank {
    rate: f64,
    mult: u64,
    down: Rows,
    up: Rows,
}

#[derive(Debug, Default)]
struct Rows {
    width: usize,
    half_band: bool,
    gains: Coefficients,
    rows: Box<[Row]>,
}
#[derive(Debug, Clone, Copy, Default)]
struct Row {
    sum: f64,
    base: u32,
    offset: u16,
    count: u16,
}
impl Row {
    // Histories are power-of-two rings of at most 256 frames, so this
    // flag disappears when the history index is wrapped.
    const REVERSED: u16 = 1 << 15;
}

impl Rows {
    fn new<I: Iterator<Item = f64>>(
        phases: usize,
        origin: usize,
        stride: usize,
        width: usize,
        mut row: impl FnMut(usize) -> I,
    ) -> Self {
        // A return can usually share its second half in reverse. This
        // estimate only sets initial capacity. Each pair is still checked.
        let expected = if stride == 1 { phases } else { phases / 2 + 1 };
        let mut gains: Vec<f64> = Vec::with_capacity((expected + 1) * width);
        let mut table = vec![Row::default(); phases];
        // Visit return phases in playback order starting at the integral
        // center. Symmetric coefficients then face the same direction
        // throughout almost every group of four consecutive frames.
        let index = |n: usize| (origin + n * stride) % phases;
        let mut padding = 0;
        let mut values = Vec::with_capacity(width);
        for n in 0..phases {
            let id = index(n);
            values.clear();
            values.extend(row(id));
            let sum = values.iter().sum();
            let offset = values.iter().take_while(|&&x| x == 0.).count();
            let end = values
                .iter()
                .rposition(|&x| x != 0.)
                .expect("a nonempty window")
                + 1;
            let values = &values[offset..end];
            let count = values.len();
            let mut entry = Row {
                base: 0,
                count: count as u16,
                offset: offset as u16,
                sum,
            };
            if n > phases / 2 && (width == 0 || stride != 1) {
                let partner = table[index(phases - n)];
                let other = partner.base as usize;
                // Evaluate both phases. Their individually accumulated
                // sums can differ even for bit-identical mirrored taps.
                if partner.count as usize == count
                    && values
                        .iter()
                        .rev()
                        .zip(&gains[other..other + count])
                        .all(|(a, b)| a.to_bits() == b.to_bits())
                {
                    entry.base = partner.base;
                    entry.offset |= Row::REVERSED;
                    table[id] = entry;
                    continue;
                }
            }
            // Share the zero guard between adjacent rows. A shortened
            // window (notably a sinc root) may need a larger guard.
            let zeros = width.saturating_sub(count);
            if width != 0 {
                assert!(count <= width);
                gains.resize(gains.len() + zeros.saturating_sub(padding), 0.);
            }
            entry.base = gains.len() as u32;
            table[id] = entry;
            gains.extend_from_slice(values);
            gains.resize(gains.len() + zeros, 0.);
            padding = zeros;
        }
        // Check every skipped tap at setup. All phases must share the
        // one row, with the center at an odd index after trimming.
        let half_band = width != 0 && phases == 1 && {
            let row = table[0];
            let start = row.base as usize;
            let count = row.count as usize;
            count % 4 == 3
                && (1..count)
                    .step_by(2)
                    .all(|i| i == count / 2 || gains[start + i] == 0.)
        };
        Self {
            width,
            half_band,
            gains: Coefficients::from(gains),
            rows: table.into_boxed_slice(),
        }
    }

    // Resolve the physical ring size before the dot product so the
    // inner loop keeps a constant wrap mask in both directions.
    #[inline]
    fn read_ring<const MAX: usize>(&self, frames: &[Frame], head: usize, id: usize) -> Frame {
        match frames.len() {
            64 => self.read::<64>(frames.try_into().expect("64-frame ring"), head, id),
            128 => self.read::<128>(frames.try_into().expect("128-frame ring"), head, id),
            _ => self.read::<MAX>(frames.try_into().expect("full ring"), head, id),
        }
    }
    #[inline]
    fn read_group_ring<const MAX: usize, const LANES: usize, const RETURN: bool>(
        &self,
        frames: &[Frame],
        head: usize,
        ids: [usize; LANES],
        lag: [usize; LANES],
    ) -> [Frame; LANES] {
        match frames.len() {
            64 => self.read_group::<64, LANES, RETURN>(
                frames.try_into().expect("64-frame ring"),
                head,
                ids,
                lag,
            ),
            128 => self.read_group::<128, LANES, RETURN>(
                frames.try_into().expect("128-frame ring"),
                head,
                ids,
                lag,
            ),
            _ => self.read_group::<MAX, LANES, RETURN>(
                frames.try_into().expect("full ring"),
                head,
                ids,
                lag,
            ),
        }
    }

    #[inline]
    fn read_group<const N: usize, const LANES: usize, const RETURN: bool>(
        &self,
        history: &[Frame; N],
        head: usize,
        ids: [usize; LANES],
        lag: [usize; LANES],
    ) -> [Frame; LANES] {
        // On the steady 2:1 grid every other tap is an exact zero
        // except the center. Keep the sparse four-frame path there.
        if LANES == 4 && self.half_band && lag.as_slice() == [6, 4, 2, 0] {
            let out = self.fixed_grid::<N, 4, 2>(history, head);
            return std::array::from_fn(|i| out[i]);
        }
        // When the host runs at twice the design rate, the return
        // alternates a midpoint and a unit impulse. Share a four-lane
        // dot product across the midpoints and copy each center, with
        // the original addition to positive zero for signed silence.
        if RETURN
            && LANES == 8
            && self.rows.len() == 2
            && self.rows[0].count == 1
            && (0..8).all(|i| ids[i] == (ids[0] ^ (i & 1)))
        {
            let mid = 1 - ids[0];
            let shift = lag[6 + mid];
            let ages = std::array::from_fn(|i| lag[i * 2 + mid] - shift);
            let wet = self.group::<N, 4, false>(
                history,
                head.wrapping_sub(shift),
                [&self.rows[1]; 4],
                ages,
                [0; 2],
            );
            let center = &self.rows[0];
            debug_assert_eq!(center.sum, 1.);
            debug_assert_eq!(self.gains[center.base as usize], 1.);
            return std::array::from_fn(|i| {
                if i % 2 == mid {
                    wet[i / 2]
                } else {
                    let age = lag[i] + center.offset as usize;
                    history[head.wrapping_sub(age) & (N - 1)].map(|v| 0. + v)
                }
            });
        }
        let rows = ids.map(|id| &self.rows[id]);
        // Keep each four-lane window's leading padding. Analysis can
        // start at the last lane's first nonzero tap. A return may land
        // on an isolated sinc root and needs its full head.
        let start = |i: usize| lag[i] + if RETURN { 0 } else { rows[i].offset as usize };
        let advance = [start(3), start(LANES - 1)];
        if RETURN {
            let reversed = rows.map(|r| r.offset & Row::REVERSED);
            if reversed == [Row::REVERSED; LANES] {
                return self.group::<N, LANES, true>(history, head, rows, lag, advance);
            }
            if reversed != [0; LANES] {
                // A mixed group crosses the midpoint or wrap of the
                // mirrored table. Split it before the dot products.
                if LANES == 8 {
                    let half = |i: usize| {
                        let shift = lag[i + 3];
                        let ids = std::array::from_fn(|j| ids[i + j]);
                        let lag = std::array::from_fn(|j| lag[i + j] - shift);
                        self.read_group::<N, 4, true>(history, head.wrapping_sub(shift), ids, lag)
                    };
                    let a = half(0);
                    let b = half(4);
                    return std::array::from_fn(|i| if i < 4 { a[i] } else { b[i - 4] });
                }
                return std::array::from_fn(|i| {
                    self.read(history, head.wrapping_sub(lag[i]), ids[i])
                });
            }
        }
        self.group::<N, LANES, false>(history, head, rows, lag, advance)
    }

    // A uniform grid reuses all but one sample between adjacent
    // coefficients. Midpoints read consecutive samples. The matched
    // return skips exact zero taps, keeping the center in tap order.
    #[inline]
    fn fixed_grid<const N: usize, const LANES: usize, const STEP: usize>(
        &self,
        history: &[Frame; N],
        head: usize,
    ) -> [Frame; LANES] {
        const {
            assert!(STEP == 1 || STEP == 2);
            assert!(LANES == 1 || LANES == 4 || LANES == 8);
        }
        debug_assert!(STEP == 1 || self.half_band);
        // The input midpoint uses phase one, the integral return phase zero.
        let row = &self.rows[usize::from(STEP == 1)];
        debug_assert_eq!(row.offset & Row::REVERSED, 0);
        let head = head.wrapping_sub(row.offset as usize);
        let start = row.base as usize;
        let taps = &self.gains[start..start + row.count as usize];
        let at = |i: usize| history[head.wrapping_sub(i) & (N - 1)];
        let mut sum = [[0.; 2]; LANES];
        let mut line: [Frame; LANES] = std::array::from_fn(|i| at(i * STEP));
        let mut feed = |j: usize, current: &[Frame; LANES]| {
            for (i, acc) in sum.iter_mut().enumerate() {
                let [x, y] = current[LANES - 1 - i];
                acc[0] += x * taps[j];
                acc[1] += y * taps[j];
            }
        };
        let middle = taps.len() / 2;
        let parts = if STEP == 2 {
            [0..middle, middle + 1..taps.len()]
        } else {
            [0..taps.len(), 0..0]
        };
        for part in parts {
            if part.start > 0 {
                let center = std::array::from_fn(|i| at(middle + i * STEP));
                feed(middle, &center);
            }
            for j in part.step_by(STEP) {
                line[LANES - 1] = at(j + (LANES - 1) * STEP);
                feed(j, &line);
                // A fixed shift keeps the live samples in registers.
                for k in 1..LANES {
                    line[k - 1] = line[k];
                }
            }
        }
        sum.map(|frame| frame.map(|x| x / row.sum))
    }

    // Each half of an eight-frame read uses its usual four-lane
    // coefficient padding. Share the tap loop, keeping every stereo sum
    // independent and walking each history in its original order.
    #[inline]
    fn group<const N: usize, const LANES: usize, const REVERSE: bool>(
        &self,
        history: &[Frame; N],
        head: usize,
        rows: [&Row; LANES],
        lag: [usize; LANES],
        advance: [usize; 2],
    ) -> [Frame; LANES] {
        const {
            assert!(LANES == 4 || LANES == 8);
        }
        let gains: [&[[f64; 4]]; LANES] = std::array::from_fn(|i| {
            let r = rows[i];
            let skip = (r.offset & !Row::REVERSED) as usize + lag[i] - advance[i / 4];
            debug_assert!(skip + r.count as usize <= self.width);
            let start = if REVERSE {
                r.base as usize + r.count as usize + skip - self.width
            } else {
                r.base as usize - skip
            };
            self.gains[start..start + self.width].as_chunks::<4>().0
        });
        // Reverse only the coefficient walk. Each history load feeds
        // four independent sums in their original accumulation order.
        let mut sums = [[0.; 2]; LANES];
        for j in 0..gains[0].len() {
            let chunk = if REVERSE { gains[0].len() - 1 - j } else { j };
            for i in 0..4 {
                let k = if REVERSE { 3 - i } else { i };
                for lane in 0..LANES {
                    let age = advance[lane / 4] + 4 * j + i;
                    let frame = history[head.wrapping_sub(age) & (N - 1)];
                    let gain = gains[lane][chunk][k];
                    sums[lane][0] += frame[0] * gain;
                    sums[lane][1] += frame[1] * gain;
                }
            }
        }
        std::array::from_fn(|i| sums[i].map(|x| x / rows[i].sum))
    }

    #[inline]
    fn read<const N: usize>(&self, history: &[Frame; N], head: usize, index: usize) -> Frame {
        if self.half_band {
            return self.fixed_grid::<N, 1, 2>(history, head)[0];
        }
        let row = &self.rows[index];
        let base = row.base as usize;
        let coefficients = &self.gains[base..base + row.count as usize];
        let head = head.wrapping_sub(row.offset as usize);
        let sum = if row.offset & Row::REVERSED == 0 {
            Self::dot::<N, false>(history, head, coefficients)
        } else {
            Self::dot::<N, true>(history, head, coefficients)
        };
        sum.map(|v| v / row.sum)
    }

    // Reverse the coefficient walk only, preserving the original tap order.
    #[inline]
    fn dot<const N: usize, const REVERSE: bool>(
        history: &[Frame; N],
        head: usize,
        coefficients: &[f64],
    ) -> Frame {
        let mut sum = [0.; 2];
        let (chunks, tail) = if REVERSE {
            let (tail, chunks) = coefficients.as_rchunks::<8>();
            (chunks, tail)
        } else {
            coefficients.as_chunks::<8>()
        };
        let mut h = head;
        for j in 0..chunks.len() {
            let gains = &chunks[if REVERSE { chunks.len() - 1 - j } else { j }];
            for i in 0..8 {
                let frame = history[h.wrapping_sub(i) & (N - 1)];
                let gain = gains[if REVERSE { 7 - i } else { i }];
                sum[0] += frame[0] * gain;
                sum[1] += frame[1] * gain;
            }
            h = h.wrapping_sub(8);
        }
        for age in 0..tail.len() {
            let gain = tail[if REVERSE { tail.len() - 1 - age } else { age }];
            let frame = history[h.wrapping_sub(age) & (N - 1)];
            sum[0] += frame[0] * gain;
            sum[1] += frame[1] * gain;
        }
        sum
    }
}

impl Bank {
    // For the cached rational clocks the accumulator is integral and below
    // 192,000. Rounding the multiplier up introduces less than 1/unit of
    // error since (192000 * 192000) < 2^36. This returns the same index as
    // division, including at the exact phase wrap and during pre-roll.
    #[inline]
    fn row(&self, phase: f64) -> usize {
        self.integer_row(phase as u64)
    }

    #[inline]
    fn integer_row(&self, phase: u64) -> usize {
        ((phase * self.mult) >> 36) as usize
    }

    fn build<const HZ: usize>(window: &Window, host: usize, direction: Direction) -> Self {
        debug_assert_ne!(host, HZ);
        let (mut unit, mut remainder) = (host, HZ);
        while remainder != 0 {
            (unit, remainder) = (remainder, unit % remainder);
        }
        let rate = host as f64;
        let delay = group_delay::<HZ>(rate, window.radius) as usize / 2;
        // Four consecutive outputs cover one window plus three
        // output intervals. Round the complete span just once on
        // the faster input grid, then pad to four-tap vectors.
        let span = |input: usize, output: usize| {
            ((2 * window.radius + 3) * input)
                .div_ceil(output)
                .next_multiple_of(4)
        };
        // Four ticks can span ceil(4 * host / HZ) host frames.
        // Leave the full analysis window live across those writes.
        let down = if direction == Direction::Generate {
            Rows::default()
        } else {
            Rows::new(
                HZ / unit,
                0,
                1,
                if direction == Direction::Both
                    && host > HZ
                    && 2 * delay + 1 + (4 * host).div_ceil(HZ)
                        <= capacity::<HZ>(window.radius == DRIVEN_RADIUS, rate)
                {
                    span(host, HZ)
                } else {
                    0
                },
                |row| {
                    let (count, step, start) =
                        analysis_window::<HZ>(delay, rate, (row * unit) as f64);
                    (0..count).map(move |i| window.prepare(i as f64 * step - start))
                },
            )
        };
        let up = if direction == Direction::Analyze {
            Rows::default()
        } else {
            Rows::new(
                host / unit,
                delay * (HZ / unit),
                HZ / unit,
                if direction != Direction::Both {
                    0
                } else if host > HZ {
                    2 * window.radius + 4
                } else {
                    span(HZ, host)
                },
                |row| {
                    let (count, step, start) =
                        synthesis_window::<HZ>(delay, rate, (row * unit) as f64, window.radius);
                    (0..count).map(move |i| window.prepare(i as f64 * step - start))
                },
            )
        };
        Self {
            rate,
            mult: (1u64 << 36).div_ceil(unit as u64),
            down,
            up,
        }
    }
}

// Both windows measure distance in samples of the slower clock. Phase
// is the residual after an integer-Hz tick, including for 147:320.
fn analysis_window<const HZ: usize>(half: usize, host: f64, phase: f64) -> (usize, f64, f64) {
    let slower = host.min(HZ as f64);
    let step = slower / host;
    let center = half as f64 * step + phase / host * (slower / HZ as f64);
    (2 * half + 2, step, center)
}

fn synthesis_window<const HZ: usize>(
    half: usize,
    host: f64,
    phase: f64,
    radius: usize,
) -> (usize, f64, f64) {
    let step = host.min(HZ as f64) / HZ as f64;
    let center = (half as f64 * HZ as f64 - phase) / host * step;
    let taps = (2. * radius as f64 / step).ceil() as usize + 2;
    (taps, step, center)
}

#[inline]
fn interpolate(history: &[Frame], head: usize, weights: impl Iterator<Item = f64>) -> Frame {
    let mut sum = [0.; 2];
    let mut weight = 0.;
    for (age, gain) in weights.enumerate() {
        let frame = history[head.wrapping_sub(age) & (history.len() - 1)];
        sum[0] += frame[0] * gain;
        sum[1] += frame[1] * gain;
        weight += gain;
    }
    sum.map(|v| v / weight)
}

impl<const N: usize, const HZ: usize> Analysis<N, HZ> {
    fn reset(&mut self) {
        self.input.fill([0.; 2]);
        self.host = 0;
        self.rate = 0.;
        self.delay = 0;
        self.lead = 0;
        self.wait = 0;
        self.phase = 0.;
    }

    fn configure(&mut self, rate: f64) {
        if self.rate != 0. {
            self.input.fill([0.; 2]);
        }
        self.rate = rate;
        debug_assert!(
            self.tables
                .bank
                .as_ref()
                .is_none_or(|bank| bank.rate == rate)
        );
        self.delay = group_delay::<HZ>(rate, self.tables.window.radius) as usize / 2;
        self.lead = 0;
        self.phase = rate - HZ as f64;
    }

    #[inline]
    fn center(&self) -> usize {
        self.delay + usize::from(self.lead)
    }

    #[inline]
    fn tick(&mut self) -> bool {
        if self.wait > 0 {
            self.wait -= 1;
            return false;
        }
        // On the extended graph clock (e.g. 8000.1 Hz), subtracting
        // and adding 44100 can round below the first boundary. The
        // negative pre-roll represents exactly one tick at time zero.
        if HZ == 44100 && self.phase < 0. {
            self.phase = 0.;
            return true;
        }
        self.phase += HZ as f64;
        self.next_tick()
    }

    #[inline]
    fn next_tick(&mut self) -> bool {
        if self.phase < self.rate {
            return false;
        }
        self.phase -= self.rate;
        true
    }
}

impl<const HZ: usize> Analysis<HOST, HZ> {
    #[inline]
    fn record(&mut self, input: Frame) {
        self.host = (self.host + 1) & (HOST - 1);
        self.input[self.host] = input;
    }

    #[inline]
    fn sample(&mut self) -> Option<Frame> {
        self.tick().then(|| self.downsample())
    }

    fn downsample(&self) -> Frame {
        let head = self.host + usize::from(self.lead);
        let (taps, spacing, center) = analysis_window::<HZ>(self.center(), self.rate, self.phase);
        if let Some(table) = &self.tables.bank {
            let row = table.row(self.phase);
            table.down.read_ring::<HOST>(&self.input.0, head, row)
        } else {
            interpolate(
                &self.input.0,
                head,
                (0..taps).map(|i| coefficient(&self.tables.window, i as f64 * spacing - center)),
            )
        }
    }
}

/// Analyze on the original 44.1 kHz grid without resampling the signal
/// being controlled. At higher rates wait for the right half of the
/// window before evaluating t=0. Starting earlier would change the
/// sampling phase with rate and could miss a threshold crossing.
#[derive(Debug, Default)]
pub struct Detector {
    source: Analysis,
}

impl Detector {
    pub fn prepared(c: crate::Preparation) -> Self {
        Self {
            source: Analysis::fixed(false, c, Direction::Analyze),
        }
    }
    pub fn reset(&mut self) {
        self.source.reset();
    }

    /// Number of host frames between the received sample and the
    /// control frame at the center of the latest analysis window.
    pub fn control_delay(&self) -> usize {
        self.source.delay + usize::from(self.source.phase > 0.)
    }

    #[inline]
    pub fn input(&mut self, input: Frame, rate: f64) -> Option<Frame> {
        let source = &mut self.source;
        if rate != source.rate {
            source.configure(rate);
            source.wait = source.delay as u8;
        }
        if source.delay == 0 {
            return Some(input);
        }
        source.record(input);
        source.sample()
    }

    /// A centered analysis window and one detector interval align the
    /// program signal with the two surrounding detector values.
    pub fn aligned_latency(rate: f64) -> u32 {
        if rate == 44100. {
            return 0;
        }
        group_delay::<44100>(rate, RADIUS) / 2 + (rate / 44100.).ceil() as u32
    }

    /// Read the original full-band input from the analysis ring. The
    /// number of whole host frames in a control interval rounds up, so the
    /// age in design frames can exceed one, but always stays below two.
    pub(crate) fn aligned(&self) -> (Frame, f64) {
        let source = &self.source;
        let extra = (source.rate / 44100.).ceil();
        let delay = source.delay + extra as usize;
        let index = source.host.wrapping_sub(delay) & (HOST - 1);
        let age = (extra * 44100. - source.phase) / source.rate;
        (source.input[index], age)
    }

    /// Interpolate a low-frequency generator controlled by this clock.
    pub fn interpolate(&self, [before, now]: [f64; 2]) -> f64 {
        if self.source.delay == 0 {
            return now;
        }
        if self.source.wait != 0 {
            return before;
        }
        before + (now - before) * (self.source.phase / self.source.rate)
    }
}

impl<T: Copy, const HZ: usize, const WET: usize, const DRY: usize> Bridge<T, HZ, WET, DRY> {
    /// Reset the clock and all histories in place, retaining coefficients.
    pub fn reset(&mut self) {
        self.source.reset();
        self.dry.fill([0.; 2]);
        self.settings.fill(None);
        self.uniform = false;
        self.initial = None;
        self.wet.reset();
    }

    pub(super) fn rate(&self) -> f64 {
        self.source.rate
    }

    pub fn configure(&mut self, rate: f64) {
        if self.source.rate == rate {
            return;
        }
        if self.source.rate != 0. {
            self.wet.reset();
            self.dry.fill([0.; 2]);
            self.settings.fill(None);
            self.uniform = false;
            self.initial = None;
        }
        self.source.configure(rate);
    }

    /// Count the first design sample at t=0. A fractional pre-roll
    /// changes the polarity of a divider or consumes a random draw.
    pub fn start_at_zero(&mut self, rate: f64) {
        if rate != self.source.rate {
            self.start_full_window(rate);
            if self.source.delay > 0 {
                // The symmetric window has exact zero gain at and beyond
                // its radius, even after phase rounding. Retain the old
                // row and sum order, indexing it from the next ring slot.
                self.source.lead = 1;
                self.source.delay -= 1;
                self.source.wait -= 1;
            }
        }
    }

    /// Keep both full windows if the mixed return also drives an
    /// independent host-rate process, such as a final dither.
    pub fn start_full_window(&mut self, rate: f64) {
        if rate != self.source.rate {
            self.configure(rate);
            self.source.wait = self.source.delay as u8;
        }
    }

    pub(super) fn prime(&mut self, controls: T) {
        // Use the first active settings for the leading part of the
        // analysis window. The native foreground has its own history.
        self.initial = Some(controls);
        self.settings.fill(Some(controls));
        self.uniform = true;
    }

    /// The center of the input window selects the controls. An edit on
    /// the next host frame must never affect an earlier design tick.
    #[inline]
    pub fn capture(&mut self, input: Frame, dry: Frame, controls: T) -> Option<(Frame, T)> {
        self.capture_ready(input, Some(dry), controls, None)
    }

    // A prepared 2:1 clock has just two phases, the centered input
    // and a midpoint. Other ratios use the general phase schedule.
    #[inline]
    pub(super) fn doubled(&self) -> bool {
        HZ >= 96000 && self.source.rate * 2. == HZ as f64 && self.source.tables.bank.is_some()
    }

    // Only prepared, integral clocks with at most one tick per host
    // frame have grouped analysis rows. Produce all ticks in tap order
    // and save their host-time boundaries. The control and dry paths
    // replay those times before committing the block, so an edit never
    // moves earlier.
    #[inline(never)]
    pub(super) fn analyze_down(
        &mut self,
        [left, right]: [&mut [f64]; 2],
        [a, b]: [&mut [f64]; 2],
        phase: &mut [f64],
        end: &mut [usize],
        mut next: impl FnMut(Frame) -> (Frame, Frame),
    ) -> bool {
        let s = &mut self.source;
        if s.wait > 0 {
            return false;
        }
        let Some(table) = s.tables.bank.as_ref() else {
            return false;
        };
        let rows = &table.down;
        if rows.width == 0 {
            return false;
        }
        // The bank permits four ticks of filter reads between writes.
        // Divider and gate decisions later inspect the input around
        // the window center, back through the preceding tick. Keep that
        // interval live even after the last write of this block.
        let oldest = s.center() + 1 + (table.rate as usize).div_ceil(HZ);
        if oldest + left.len() > s.input.0.len() {
            return false;
        }
        let host = table.rate as usize;
        let mut p = s.phase as usize;
        // The oldest lane still needs the entire analysis window
        // after the final write. At 147:160 the eight ticks use at most
        // nine new frames and 55 preceding ones in the 64-frame ring.
        let width =
            if !rows.half_band && 2 * s.center() + 1 + (8 * host).div_ceil(HZ) <= s.input.0.len() {
                8
            } else {
                4
            };
        let mut ids = [0; 8];
        let mut positions = [0; 8];
        let mut used = 0;
        let mut count = 0;
        for i in 0..left.len() {
            let head = s.host + i + 1;
            let (raw, filtered) = next([left[i], right[i]]);
            s.input[head] = filtered;
            [left[i], right[i]] = raw;
            p += HZ;
            if p >= host {
                p -= host;
                ids[used] = table.integer_row(p as u64);
                positions[used] = head + usize::from(s.lead);
                used += 1;
            }
            phase[i] = p as f64;
            end[i] = count + used;
            if used == width || (used > 0 && i + 1 == left.len()) {
                let head = positions[used - 1];
                // Complete a partial group with copies of the last
                // lane. There are no speculative reads past the block.
                for j in used..width {
                    positions[j] = head;
                    ids[j] = ids[used - 1];
                }
                let frames = &*s.input.0;
                let write = |[x, y]: Frame| {
                    a[count] = x;
                    b[count] = y;
                    count += 1;
                };
                if used > 4 {
                    let lag = positions.map(|v| head - v);
                    let out = rows.read_group_ring::<HOST, 8, false>(frames, head, ids, lag);
                    out.into_iter().take(used).for_each(write);
                } else {
                    let lag = std::array::from_fn(|j| head - positions[j]);
                    let ids = std::array::from_fn(|j| ids[j]);
                    let out = rows.read_group_ring::<HOST, 4, false>(frames, head, ids, lag);
                    out.into_iter().take(used).for_each(write);
                }
                used = 0;
            }
        }
        true
    }

    #[inline]
    pub(super) fn receive(&mut self, phase: f64, dry: Option<Frame>, settings: T) {
        self.source.host = (self.source.host + 1) & (HOST - 1);
        self.source.phase = phase;
        if DRY > 0
            && let Some(dry) = dry
        {
            self.dry[self.source.host] = dry;
        }
        self.uniform = false;
        self.settings[self.source.host] = Some(settings);
    }

    #[inline]
    pub(super) fn paired(&self) -> bool {
        self.doubled()
            && self.source.wait == 0
            && self.source.phase == 0.
            && self.wet.frames.len() == 128
            && self.source.input.0.len() == 64
            && self
                .source
                .tables
                .bank
                .as_ref()
                .is_some_and(|bank| bank.up.half_band)
    }

    #[inline]
    pub(super) fn block_dry(
        &mut self,
        i: usize,
        frame: Frame,
        delay: usize,
    ) -> (Frame, (usize, usize)) {
        let write = (self.source.host + i + 1) & (HOST - 1);
        let read = write.wrapping_sub(self.source.delay + self.source.center()) & (HOST - 1);
        let dry = if DRY > 0 {
            self.dry[write] = frame;
            self.dry[read.wrapping_sub(delay)]
        } else {
            [0.; 2]
        };
        (dry, (write, read))
    }

    // On the steady 2:1 grid a midpoint and a center arrive together.
    // Leave the host cursor at the start until every delayed control
    // has been consumed. No phase, lag or count arrays are needed.
    pub(super) fn analyze_pairs(
        &mut self,
        next: impl Fn(usize) -> Frame,
        a: &mut [f64],
        b: &mut [f64],
    ) {
        debug_assert_eq!(a.len(), b.len());
        debug_assert!(a.len().is_multiple_of(2));
        let n = a.len() / 2;
        if n == 1 {
            let samples = self.midpoints::<1>(0, 1, next);
            self.interleave(0, samples, a, b);
            return;
        }
        let mut start = 0;
        while start + 8 <= n {
            let samples = self.midpoints::<8>(start, 8, |j| next(start + j));
            self.interleave(start, samples, a, b);
            start += 8;
        }
        if start < n {
            let rem = n - start;
            if rem <= 4 {
                let samples = self.midpoints::<4>(start, rem, |j| next(start + j));
                self.interleave(start, samples, a, b);
            } else {
                let samples = self.midpoints::<8>(start, rem, |j| next(start + j));
                self.interleave(start, samples, a, b);
            }
        }
    }

    #[inline]
    fn interleave<const LANES: usize>(
        &self,
        start: usize,
        midpoints: [Frame; LANES],
        a: &mut [f64],
        b: &mut [f64],
    ) {
        for (i, middle) in midpoints.into_iter().take(a.len() / 2 - start).enumerate() {
            let j = start + i;
            let t = self.source.host + j + 1;
            let sample = self.source.input[t.wrapping_sub(self.source.delay)];
            [a[2 * j], b[2 * j]] = middle;
            [a[2 * j + 1], b[2 * j + 1]] = sample.map(|v| 0. + v);
        }
    }

    // i=0 is the center just before the first integral sample.
    // Subsequent centers can fall inside this block. The host cursor
    // stays put until every old control has been consumed.
    #[inline]
    pub(super) fn block_control<'a, const DENSE: bool>(
        &'a self,
        i: usize,
        curve: &'a [T],
    ) -> &'a T {
        if i <= self.source.delay {
            self.settings[(self.source.host + i).wrapping_sub(self.source.delay)]
                .as_ref()
                .or(self.initial.as_ref())
                .expect("control history")
        } else {
            &curve[if DENSE { i - self.source.delay - 1 } else { 0 }]
        }
    }

    /// A uniform control history is valid at every delayed read position.
    /// Any per-frame write or clock reset clears the flag.
    #[inline]
    pub(super) fn uniform_controls(&self) -> Option<&T> {
        self.initial.as_ref().filter(|_| self.uniform)
    }

    /// Once a single setting fills every readable position, the older
    /// history can never be selected again. Fill the whole ring once
    /// and leave it in place until an actual edit.
    pub(super) fn finish_block<const DENSE: bool>(
        &mut self,
        n: usize,
        phase: f64,
        curve: &[T],
        held: bool,
    ) {
        if !held {
            if !DENSE && n > self.source.delay {
                self.prime(curve[0]);
            } else {
                self.uniform = false;
                for i in 0..n {
                    self.settings[self.source.host + i + 1] =
                        Some(curve[if DENSE { i } else { 0 }]);
                }
            }
        }
        self.source.host = (self.source.host + n) & (HOST - 1);
        self.source.phase = phase;
    }

    #[inline(never)]
    pub(super) fn midpoints<const LANES: usize>(
        &mut self,
        offset: usize,
        count: usize,
        next: impl Fn(usize) -> Frame,
    ) -> [Frame; LANES] {
        let s = &mut self.source;
        let rows = &s
            .tables
            .bank
            .as_ref()
            .expect("paired analysis requires a prepared bank")
            .down;
        let host = s.host + offset;
        // The 2:1 analysis spans at most 56 host periods, even on
        // the longer high-gain window. Reuse its fixed mask per tap.
        debug_assert!((1..=LANES).contains(&count));
        debug_assert!(2 * s.center() + LANES <= s.input.0.len());
        let history: &mut [Frame; 64] = s.input.0.as_mut().try_into().expect("2:1 analysis ring");
        // Each new host frame supplies an interpolated midpoint
        // followed by the original sample. Only forecast midpoints.
        for i in 0..count {
            history[(host + 1 + i) & 63] = next(i);
        }
        // A partial group uses the same tap offsets. Advancing the
        // read head by LANES cancels the lag of the active prefix.
        // Discard spare outputs, never write or advance for them.
        rows.fixed_grid::<64, LANES, 1>(history, host + LANES + usize::from(s.lead))
    }

    #[inline]
    pub(super) fn capture_ready(
        &mut self,
        input: Frame,
        dry: Option<Frame>,
        controls: T,
        ready: Option<Frame>,
    ) -> Option<(Frame, T)> {
        if self.source.delay == 0 {
            if DRY > 0
                && let Some(dry) = dry
            {
                self.dry[self.source.host] = dry;
            }
            return Some((input, controls));
        }
        if ready.is_some() {
            self.source.host = (self.source.host + 1) & (HOST - 1);
        } else {
            self.source.record(input);
        }
        if DRY > 0
            && let Some(dry) = dry
        {
            self.dry[self.source.host] = dry;
        }
        self.uniform = false;
        self.settings[self.source.host] = Some(controls);
        self.initial.get_or_insert(controls);
        if !self.source.tick() {
            return None;
        }
        let sample = ready.unwrap_or_else(|| self.source.downsample());
        Some((sample, self.parameters()))
    }

    /// A host frame can cover several design instants at lower rates.
    #[inline]
    pub(super) fn next(&mut self) -> Option<(Frame, T)> {
        if self.source.wait > 0 || !self.source.next_tick() {
            return None;
        }
        // The second tick of a doubled design rate lands on the
        // integer center. Its only nonzero tap and its sum are both
        // one. Keep the addition to positive zero for signed silence.
        if self.doubled() && self.source.phase == 0. {
            let sample = self.source.input[self.source.host.wrapping_sub(self.source.delay)];
            return Some((sample.map(|x| 0. + x), self.parameters()));
        }
        Some((self.source.downsample(), self.parameters()))
    }

    /// Louder of the raw frame carrying this tick’s controls and, when
    /// conversion provides lookahead, its immediate successor.
    /// A reconstruction filter may still ring after the host goes quiet.
    #[inline]
    pub(super) fn input_at_tick(&self, direct: Frame) -> Frame {
        let s = &self.source;
        if s.delay == 0 {
            return direct;
        }
        let age = s.delay + usize::from(s.phase > 0.);
        let center = s.host.wrapping_sub(age);
        let now = s.input[center & (HOST - 1)];
        let next = s.input[center.wrapping_add(1) & (HOST - 1)];
        if crate::math::peak(next) > crate::math::peak(now) {
            next
        } else {
            now
        }
    }

    pub(super) fn parameters(&self) -> T {
        let age = self.source.delay + usize::from(self.source.phase > 0.);
        self.settings[self.source.host.wrapping_sub(age)]
            .or(self.initial)
            .expect("controls")
    }

    #[inline]
    pub fn push(&mut self, frame: Frame) {
        self.wet.push(frame);
    }

    /// Require a gap at least one design interval wide. DeRez ignores
    /// the same half-ULP residue here as at its quantizer. An isolated
    /// host impulse between design frames must reach a neighboring tick.
    #[inline]
    pub(super) fn silent_interval(&self) -> [bool; 2] {
        let s = &self.source;
        if s.delay == 0 {
            return [false; 2];
        }
        // The center lies phase / HZ host samples behind the read head.
        // Include its immediate neighbors even near a 1:1 conversion.
        let span = (0.5 * s.rate).max(HZ as f64);
        let before = ((span + s.phase) / HZ as f64) as usize;
        let after = ((span - s.phase) / HZ as f64) as usize;
        let start = s.host.wrapping_sub(s.delay + before) & (HOST - 1);
        std::array::from_fn(|ch| {
            (0..=before + after)
                .all(|n| s.input[(start + n) & (HOST - 1)][ch].abs() <= f64::EPSILON * 0.5)
        })
    }

    /// A divider remembers an extra crossing for the rest of a note.
    /// Suppress pre-ringing before an onset and retain the polarity of
    /// the first sample. Cover the preceding design interval so even a
    /// single host impulse between ticks can excite the divider.
    #[inline]
    pub fn divider_input(&self, frame: Frame) -> Frame {
        let s = &self.source;
        if s.delay == 0 {
            return frame;
        }
        let fraction = usize::from(s.phase > 0.);
        let center = s.host.wrapping_sub(s.delay + fraction);
        // A fractional previous tick already covered the right-hand
        // sample of its bracket. Never count that onset a second time.
        let width = ((s.phase + s.rate) / HZ as f64) as usize - fraction;
        std::array::from_fn(|ch| {
            let at = |i| s.input[center.wrapping_sub(i) & (HOST - 1)][ch];
            let next = s.input[center.wrapping_add(1) & (HOST - 1)][ch];
            if at(width) != 0. || at(width + 1) != 0. {
                // After a hard stop a ringing negative lobe must not
                // arm the next half-cycle. Keep isolated zero crossings.
                return if at(0) == 0. && next == 0. {
                    0.
                } else {
                    frame[ch]
                };
            }
            // A fractional tick includes the right-hand sample of its
            // bracket, even when no whole samples separate the brackets.
            // A faint first sample followed by a loud one can otherwise
            // give the sinc pre-ring the opposite sign to the onset.
            let first = (0..width)
                .rev()
                .map(at)
                .find(|&v| v != 0.)
                .unwrap_or(if fraction == 0 { 0. } else { next });
            if first == 0. || first.is_sign_negative() != frame[ch].is_sign_negative() {
                first
            } else {
                frame[ch]
            }
        })
    }

    /// Return the aligned wet and dry pair on each host frame.
    #[inline]
    pub fn frame(&self) -> (Frame, Frame) {
        (self.wet.frame(&self.source), self.direct())
    }

    /// Reconstruct a processor with its own delay in design ticks. Supply
    /// the dry input to capture with its whole-frame delay already applied.
    /// The wet return needs only the fractional part of that wait.
    #[inline]
    pub fn frame_with_lookahead<const FRAMES: usize>(&self) -> (Frame, Frame) {
        let (_, offset) = super::alignment::<HZ, FRAMES>(self.rate());
        (self.reconstruct(self.phase(), offset), self.direct())
    }

    /// Age in design frames of the gain applied to this delayed host
    /// frame. Read after processing all design ticks for the input.
    /// A slowly varying gain can use linear interpolation at this age
    /// without band-limiting the signal it multiplies.
    #[inline]
    pub fn control_age(&self) -> f64 {
        if self.source.delay == 0 {
            return 0.;
        }
        (self.source.center() as f64 * HZ as f64 - self.source.phase) / self.source.rate
    }

    pub(super) fn indices(&self) -> (usize, usize) {
        let write = self.source.host;
        (
            write,
            write.wrapping_sub(self.source.delay + self.source.center()) & (HOST - 1),
        )
    }

    pub(super) fn direct(&self) -> Frame {
        if DRY == 0 {
            [0.; 2]
        } else {
            self.dry[self.indices().1]
        }
    }

    pub(crate) fn phase(&self) -> f64 {
        self.source.phase
    }

    #[inline]
    pub(super) fn delayed_direct(&self, frames: usize) -> Frame {
        if DRY == 0 {
            [0.; 2]
        } else {
            self.dry[self.indices().1.wrapping_sub(frames) & (HOST - 1)]
        }
    }

    // An eight-frame read combines two adjacent four-frame windows.
    // The earlier window needs four more host intervals, plus any
    // fractional lookahead. Compare that span in design ticks against
    // the actual ring space left beyond the padded dot product.
    #[inline]
    pub(super) fn return_lanes(&self, offset: f64) -> usize {
        let Some(bank) = &self.source.tables.bank else {
            return 0;
        };
        let rows = &bank.up;
        if rows.width == 0 {
            return 0;
        }
        let spare = self.wet.frames.len().saturating_sub(rows.width);
        if !rows.half_band && spare as f64 * bank.rate >= (4 * HZ) as f64 + offset {
            8
        } else {
            4
        }
    }

    // At 2:1 every host frame ends on an integral design tick.
    // The outputs share one phase, and a one-tick lookahead
    // moves the read head back one tick without changing that phase.
    #[inline]
    pub(super) fn reconstruct_pairs<const LANES: usize>(
        &mut self,
        count: usize,
        lookahead: bool,
        next: impl Fn(usize) -> Frame,
    ) -> [Frame; LANES] {
        debug_assert!(self.paired());
        debug_assert!((1..=LANES).contains(&count));
        // A grouped 2:1 return needs 112 ticks plus lookahead. Even
        // for a 192 kHz design with WET=256, activation at 96 kHz
        // retains 128 ticks. Keep the logical cursor modulo WET.
        let frames: &mut [Frame; 128] = self
            .wet
            .frames
            .as_mut()
            .try_into()
            .expect("2:1 return ring");
        let tick = self.wet.tick;
        for j in 0..2 * count {
            frames[(tick + j + 1) & 127] = next(j);
        }
        self.wet.tick = (tick + 2 * count) & (WET - 1);
        // As for midpoints, the active prefix is independent of lane width.
        let head = (tick + 2 * LANES).wrapping_sub(usize::from(lookahead));
        let bank = self
            .source
            .tables
            .bank
            .as_ref()
            .expect("paired return requires a prepared bank");
        bank.up.fixed_grid::<128, LANES, 2>(frames, head)
    }

    #[inline]
    pub(super) fn reconstruct_group<const LEN: usize>(
        &self,
        mut phase: [f64; LEN],
        mut lag: [usize; LEN],
        offset: f64,
    ) -> [Frame; LEN] {
        let s = &self.source;
        let table = s
            .tables
            .bank
            .as_ref()
            .expect("grouped return requires a prepared bank");
        let mut tick = self.wet.tick;
        if offset != 0. {
            // A lookahead delays the same sampling grid by a fixed
            // physical interval. Move the common read head back with
            // the last lane and express the others relative to it.
            let mut shift = [0; LEN];
            for i in 0..LEN {
                (phase[i], shift[i]) = self.offset(phase[i], offset);
            }
            tick = tick.wrapping_sub(shift[LEN - 1]) & (WET - 1);
            for i in 0..LEN {
                lag[i] = lag[i] + shift[i] - shift[LEN - 1];
            }
        }
        let ids = phase.map(|p| table.row(p));
        table
            .up
            .read_group_ring::<WET, LEN, true>(&self.wet.frames, tick, ids, lag)
    }

    #[inline]
    fn offset(&self, phase: f64, offset: f64) -> (f64, usize) {
        // A lookahead's direct path can only arrive on a whole host
        // frame. Read the wet return earlier by the fractional excess
        // wait. Moving the head back keeps the table phase in [0,rate).
        let mut phase = phase - offset;
        if offset != 0. && phase < 0. {
            let frames = (-phase / self.source.rate).ceil();
            phase += frames * self.source.rate;
            return (phase, frames as usize);
        }
        (phase, 0)
    }

    #[inline]
    pub(crate) fn reconstruct(&self, phase: f64, offset: f64) -> Frame {
        let (phase, shift) = self.offset(phase, offset);
        let tick = self.wet.tick.wrapping_sub(shift) & (WET - 1);
        self.wet.at(&self.source, phase, tick)
    }
}

#[derive(Debug)]
struct Synthesis<const WET: usize = 64, Frames = [Frame; WET]> {
    frames: Frames,
    tick: usize,
}

impl<const WET: usize> Default for Synthesis<WET> {
    fn default() -> Self {
        Self {
            frames: [[0.; 2]; WET],
            tick: 0,
        }
    }
}

impl<const WET: usize> Synthesis<WET, Box<[Frame]>> {
    fn prepared<const HZ: usize>(high_gain: bool, clock: crate::Preparation) -> Self {
        // The longest grouped return spans the full window plus three
        // output intervals, rounded up to four taps for the dot product.
        // Reserve one extra output interval for fractional lookahead.
        let capacity = match clock.rate() {
            None => WET,
            Some(rate) if rate == HZ as f64 => 1,
            Some(rate) => {
                let radius = if high_gain { DRIVEN_RADIUS } else { RADIUS };
                let ratio = (HZ as f64 / rate).max(1.);
                let span = (((2 * radius + 3) as f64 * ratio).ceil() as usize).next_multiple_of(4);
                // Only instantiate the two smaller dot products. Keep
                // the full static bound for any wider window.
                match span + ratio.ceil() as usize {
                    0..=64 => 64,
                    65..=128 if WET >= 128 => 128,
                    _ => WET,
                }
            }
        };
        Self {
            frames: vec![[0.; 2]; capacity].into_boxed_slice(),
            tick: 0,
        }
    }
}

impl<const WET: usize, Frames: AsRef<[Frame]> + AsMut<[Frame]>> Synthesis<WET, Frames> {
    fn reset(&mut self) {
        self.frames.as_mut().fill([0.; 2]);
        self.tick = 0;
    }

    #[inline]
    fn push(&mut self, frame: Frame) {
        self.tick = (self.tick + 1) & (WET - 1);
        let frames = self.frames.as_mut();
        frames[self.tick & (frames.len() - 1)] = frame;
    }

    #[inline]
    fn frame<const N: usize, const HZ: usize>(&self, clock: &Analysis<N, HZ>) -> Frame {
        self.at(clock, clock.phase, self.tick)
    }

    #[inline]
    fn at<const N: usize, const HZ: usize>(
        &self,
        clock: &Analysis<N, HZ>,
        phase: f64,
        tick: usize,
    ) -> Frame {
        let frames = self.frames.as_ref();
        if clock.delay == 0 {
            return frames[tick & (frames.len() - 1)];
        }
        let (taps, step, center) = synthesis_window::<HZ>(
            clock.center(),
            clock.rate,
            phase,
            clock.tables.window.radius,
        );
        if let Some(table) = &clock.tables.bank {
            table.up.read_ring::<WET>(frames, tick, table.row(phase))
        } else {
            interpolate(
                frames,
                tick,
                (0..taps).map(|i| coefficient(&clock.tables.window, i as f64 * step - center)),
            )
        }
    }
}

/// Reconstruct the signed input with the same timing and bandwidth
/// as the wet output. Apply the detector gain to only the part of the
/// native signal not represented on that grid. This keeps ultrasonic
/// information without leaking dry signal during full gain reduction.
#[derive(Debug)]
pub(crate) struct GainReturn<const D: usize> {
    program: Synthesis,
    // At most 25 detector ticks from the center of the return window.
    levels: [[f64; D]; 32],
    primed: bool,
}
impl<const D: usize> Default for GainReturn<D> {
    fn default() -> Self {
        Self {
            program: Synthesis::default(),
            levels: [[0.; D]; 32],
            primed: false,
        }
    }
}

impl<const D: usize> GainReturn<D> {
    pub(crate) fn prepare<T: Copy>(&mut self, clock: &mut Parallel<T>, rate: f64) {
        if clock.rate() != rate {
            clock.start_full_window(rate);
            *self = Self::default();
        }
    }
    #[inline]
    pub(crate) fn push<T: Copy, const N: usize>(
        &mut self,
        clock: &mut Parallel<T>,
        input: Frame,
        wet: [f64; N],
        gain: [f64; D],
    ) {
        // A mono kernel can return its signed input in the spare lane.
        // Stereo needs both lanes for audio and a second synthesis filter.
        if N == 1 {
            clock.push([wet[0], input[0]]);
        } else {
            clock.push([wet[0], wet[1]]);
            self.program.push(input);
        }
        // Before frame zero the two reconstruction filters can already
        // ring. Hold the first gain so a dry input still cancels exactly.
        if !self.primed {
            self.levels.fill(gain);
            self.primed = true;
        }
        self.levels[clock.wet.tick & 31] = gain;
    }
    #[inline]
    pub(crate) fn output<T: Copy, const N: usize>(&self, clock: &Parallel<T>) -> [f64; N] {
        let (wet, dry) = clock.frame();
        let age = clock.control_age();
        let index = clock.wet.tick.wrapping_sub(age as usize);
        let a = self.levels[index & 31];
        let b = self.levels[index.wrapping_sub(1) & 31];
        const { assert!(D == 1 || D == N) }
        let gains: [f64; D] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * age.fract());
        if gains == [0.; D] {
            return std::array::from_fn(|i| wet[i]);
        }
        let represented = if N == 1 {
            [wet[1], 0.]
        } else {
            self.program.frame(&clock.source)
        };
        std::array::from_fn(|i| {
            let gain = gains[if D == 1 { 0 } else { i }];
            // A fully closed lane must preserve even the sign of zero.
            if gain == 0. {
                wet[i]
            } else {
                wet[i] + gain * (dry[i] - represented[i])
            }
        })
    }
}

/// An independent generator has no input to resample and no dry path
/// to delay. Retain only the 44.1 kHz output window and clock.
#[derive(Debug, Default)]
pub struct Generator {
    clock: Analysis<0>,
    output: Synthesis,
}

impl Generator {
    pub fn prepared(c: crate::Preparation) -> Self {
        Self {
            clock: Analysis::fixed(false, c, Direction::Generate),
            output: Default::default(),
        }
    }
    pub fn reset(&mut self) {
        self.clock.reset();
        self.output.reset();
    }

    #[inline]
    pub fn render(&mut self, rate: f64, generate: impl FnOnce() -> Frame) -> Frame {
        if rate != self.clock.rate {
            self.clock.configure(rate);
            self.output.reset();
        }
        if self.clock.delay == 0 {
            return generate();
        }
        if self.clock.tick() {
            self.output.push(generate());
        }
        self.output.frame(&self.clock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn direct_setup_matches_the_continuous_grid_at_integer_ratios() {
        for high_gain in [false, true] {
            let grid = Window::new(high_gain);
            let direct = Window::empty(high_gain);
            for host in [88200, 132300, 176400] {
                let reference = Bank::build::<44100>(&grid, host, Direction::Both);
                let prepared = Bank::build::<44100>(&direct, host, Direction::Both);
                for (a, b) in [(reference.up, prepared.up), (reference.down, prepared.down)] {
                    assert!(
                        a.gains
                            .iter()
                            .map(|x| x.to_bits())
                            .eq(b.gains.iter().map(|x| x.to_bits()))
                    );
                    assert!(
                        a.rows
                            .iter()
                            .map(|r| r.sum.to_bits())
                            .eq(b.rows.iter().map(|r| r.sum.to_bits()))
                    );
                }
            }
        }
    }

    #[test]
    fn a_fixed_host_retains_only_the_phases_it_can_reach() {
        let prepare = |hz| Parallel::<()>::prepared(crate::Preparation::new(hz));
        let native = prepare(44100.);
        let active = prepare(48000.);
        let other = prepare(96000.);
        let pull_down = prepare(47952.048);
        let fractional = prepare(45000.5);
        let changing = Parallel::<()>::default();
        assert_eq!(native.source.input.0.len(), 1);
        assert!(native.source.tables.bank.is_none());
        assert!(native.source.tables.window.samples.is_empty());
        assert!(active.source.tables.window.samples.is_empty());
        assert_eq!(active.source.tables.bank.as_ref().unwrap().rate, 48000.);
        assert_eq!(other.source.tables.bank.as_ref().unwrap().rate, 96000.);
        assert!(Arc::ptr_eq(
            &active.source.tables,
            &prepare(48000.).source.tables
        ));
        assert!(Arc::ptr_eq(
            &fractional.source.tables,
            &pull_down.source.tables
        ));
        assert!(fractional.source.tables.bank.is_none());
        assert!(!fractional.source.tables.window.samples.is_empty());
        assert!(Arc::ptr_eq(
            &fractional.source.tables,
            &changing.source.tables
        ));
    }

    #[test]
    fn one_way_converters_skip_the_unused_filter() {
        let clock = crate::Preparation::new(48000.);
        let detector = Detector::prepared(clock);
        let generator = Generator::prepared(clock);
        let full = Parallel::<()>::prepared(clock);
        let analysis = detector.source.tables.bank.as_ref().unwrap();
        let synthesis = generator.clock.tables.bank.as_ref().unwrap();
        let both = full.source.tables.bank.as_ref().unwrap();
        assert!(analysis.up.rows.is_empty());
        assert!(synthesis.down.rows.is_empty());
        assert_eq!(analysis.down.rows.len(), both.down.rows.len());
        assert_eq!(synthesis.up.rows.len(), both.up.rows.len());
    }

    #[test]
    fn returning_phases_keep_their_own_gain_across_every_mirror_boundary() {
        let window = Window::new(false);
        let input: [Frame; 128] =
            std::array::from_fn(|i| [(i as f64 * 2.3).sin(), (i as f64 * 1.7).cos()]);
        for host in [48000, 96000, 192000] {
            let bank = Bank::build::<44100>(&window, host, Direction::Both);
            let phases = bank.up.rows.len();
            assert!(bank.up.gains.len() < (phases / 2 + 4) * bank.up.width);
            let delay = full_window_latency(bank.rate) as usize / 2;
            for i in 0..phases {
                let rows = std::array::from_fn(|j| (i + j) * 147 % phases);
                let lag = [3, 2, 1, 0];
                let result = bank.up.read_group::<128, 4, true>(&input, i, rows, lag);
                for j in 0..4 {
                    let phase = (rows[j] * (host / phases)) as f64;
                    let (count, step, center) =
                        synthesis_window::<44100>(delay, bank.rate, phase, RADIUS);
                    let expected = interpolate(
                        &input,
                        i.wrapping_sub(lag[j]),
                        (0..count).map(|k| coefficient(&window, k as f64 * step - center)),
                    );
                    assert_eq!(result[j].map(f64::to_bits), expected.map(f64::to_bits));
                }
            }
        }
    }

    #[test]
    fn slower_fractional_hosts_use_exactly_one_window() {
        for (hz, slower_design) in [(45_454.545_f64, 49), (47_952.048, 53)] {
            for rate in [hz.next_down(), hz, hz.next_up()] {
                assert_eq!(latency::<48000>(rate), 47);
                assert_eq!(latency::<96000>(rate), 47);
                assert_eq!(latency::<192000>(rate), 47);
                assert_eq!(latency::<44100>(rate), slower_design);
            }
        }
    }

    #[test]
    fn gain_interpolation_tracks_the_delayed_input_on_fractional_clocks() {
        for rate in [44100., 44101., 48000., 88200., 95999.5, 96000., 192000.] {
            let mut bridge = Parallel::<()>::default();
            bridge.start_at_zero(rate);
            let delay = parallel_latency(rate) as usize;
            let mut tick = -1.;
            for i in 0..2048 {
                if bridge.capture([0.; 2], [0.; 2], ()).is_some() {
                    bridge.push([0.; 2]);
                    tick += 1.;
                }
                let age = bridge.control_age();
                assert!((0.0..25.0).contains(&age), "{rate}, {i}, {age}");
                if i >= delay {
                    let expected = (i - delay) as f64 * 44100. / rate;
                    assert!((tick - age - expected).abs() < 1e-10, "{rate}, {i}");
                }
            }
        }
    }

    #[test]
    fn reference_resets_and_rate_changes_share_one_continuous_window() {
        let mut bridge = Parallel::<()>::default();
        let tables = Arc::clone(&bridge.source.tables);
        let _busy = tables.lock_setup();
        for rate in [48000., 96000., 48001.25, 44100.] {
            bridge.start_at_zero(rate);
            for _ in 0..256 {
                if let Some((frame, ())) = bridge.capture([1.; 2], [1.; 2], ()) {
                    bridge.push(frame);
                }
            }
            bridge.reset();
            assert!(Arc::ptr_eq(&tables, &bridge.source.tables));
            assert_eq!(bridge.frame(), ([0.; 2], [0.; 2]));
        }
    }

    #[test]
    fn detectors_sample_the_same_instants_even_at_fractional_rates() {
        for rate in [44100, 48000, 88199, 88200, 96000, 191999, 192000] {
            let mut clock = super::Detector::default();
            let delay = super::full_window_latency(rate as f64) as usize / 2;
            let mut ticks = 0;
            for i in 0..rate / 10 + delay {
                let x = (std::f64::consts::TAU * 9010. * i as f64 / rate as f64).sin();
                if let Some([l, r]) = clock.input([x, -x], rate as f64) {
                    if ticks == 0 {
                        assert_eq!(i, delay);
                    }
                    if ticks > 32 {
                        let expected =
                            (std::f64::consts::TAU * 9010. * f64::from(ticks) / 44100.).sin();
                        assert!(
                            (expected - l).abs() < 0.0001,
                            "{rate}, tick {ticks}: {l} vs {expected}"
                        );
                        assert_eq!(r, -l);
                    }
                    ticks += 1;
                }
            }
            assert_eq!(ticks, 4410);
        }
    }

    #[test]
    fn prepared_returns_keep_the_whole_window_and_reset_in_place() {
        fn check<const HZ: usize, const WET: usize>(host: f64, high_gain: bool, len: usize) {
            let mut active = Bridge::<(), HZ, WET>::fixed(high_gain, crate::Preparation::new(host));
            let mut reference = Bridge::<(), HZ, WET>::new(high_gain);
            assert_eq!(reference.wet.frames.len(), WET);
            assert_eq!(active.wet.frames.len(), len);
            let address = active.wet.frames.as_ptr();
            let (_, offset) = super::super::alignment::<HZ, 1>(host);
            for _ in 0..2 {
                active.start_at_zero(host);
                reference.start_at_zero(host);
                for i in 0..513 {
                    let x = f64::from(i);
                    let sample = [x.sin(), x.cos()];
                    let mut tick = active.capture(sample, sample, ());
                    assert_eq!(tick, reference.capture(sample, sample, ()));
                    while let Some((input, ())) = tick {
                        active.push(input);
                        reference.push(input);
                        tick = active.next();
                        assert_eq!(tick, reference.next());
                    }
                    let output = |c: &Bridge<(), HZ, WET>| {
                        c.reconstruct(c.phase(), offset).map(f64::to_bits)
                    };
                    assert_eq!(output(&active), output(&reference));
                }
                active.reset();
                reference.reset();
                assert_eq!(active.wet.frames.as_ptr(), address);
                assert!(active.wet.frames.iter().all(|v| *v == [0.; 2]));
            }
        }
        check::<44100, 64>(44100., true, 1);
        check::<44100, 128>(44100.1, true, 64);
        check::<48000, 128>(44100., false, 64);
        check::<96000, 128>(47952.048, false, 128);
        check::<96000, 128>(88200., false, 64);
        check::<192000, 256>(44100., false, 256);
        check::<192000, 256>(96000., false, 128);
        check::<192000, 256>(176400., false, 64);
        check::<192000, 256>(192000., false, 1);
    }

    #[test]
    fn shortening_the_wait_preserves_the_full_window_at_every_edge() {
        // Compare the design-domain input, selected control and both
        // output paths against an unshifted pair of complete filters.
        fn check<const HZ: usize, const WET: usize>(host: f64, high_gain: bool, prepared: bool) {
            let clock = if prepared {
                crate::Preparation::new(host)
            } else {
                Default::default()
            };
            let make = || Bridge::<usize, HZ, WET>::fixed(high_gain, clock);
            let (mut fast, mut full) = (make(), make());
            let radius = if high_gain { DRIVEN_RADIUS } else { RADIUS };
            let latency = if high_gain {
                driven_latency(host)
            } else {
                latency::<HZ>(host)
            };
            let lead = (group_delay::<HZ>(host, radius) - latency) as usize;
            for pass in 0..2 {
                fast.reset();
                full.reset();
                fast.start_at_zero(host);
                full.start_full_window(host);
                let mut pending = std::collections::VecDeque::new();
                let mut returns = std::collections::VecDeque::new();
                for i in 0..512 {
                    let input = match (i + pass) % 17 {
                        0 => [-0., 0.],
                        1 => [0.25, -0.75],
                        _ => [(i as f64 * 2.31).sin(), (i as f64 * 1.67).cos()],
                    };
                    let mut tick = fast.capture(input, input, i);
                    while let Some((x, p)) = tick {
                        pending.push_back((x.map(f64::to_bits), p));
                        fast.push([x[0] * 0.69, x[1] + 0.125]);
                        tick = fast.next();
                    }
                    tick = full.capture(input, input, i);
                    while let Some((x, p)) = tick {
                        assert_eq!(pending.pop_front(), Some((x.map(f64::to_bits), p)));
                        full.push([x[0] * 0.69, x[1] + 0.125]);
                        tick = full.next();
                    }
                    let bits =
                        |(wet, dry): (Frame, Frame)| [wet.map(f64::to_bits), dry.map(f64::to_bits)];
                    returns.push_back([bits(fast.frame()), bits(fast.frame_with_lookahead::<1>())]);
                    if i >= lead {
                        assert_eq!(
                            returns.pop_front().unwrap(),
                            [bits(full.frame()), bits(full.frame_with_lookahead::<1>())],
                            "{HZ} Hz at {host}, frame {i}"
                        );
                    }
                }
            }
        }
        for rate in [
            44100., 45018., 45019., 47952.048, 48000., 48999., 48999.5, 49000., 49001., 88200.,
            96000., 132300., 176400., 192000.,
        ] {
            for prepared in [false, true] {
                check::<44100, 64>(rate, false, prepared);
                check::<44100, 64>(rate, true, prepared);
                check::<48000, 128>(rate, false, prepared);
                check::<96000, 128>(rate, false, prepared);
                check::<192000, 256>(rate, false, prepared);
            }
        }
    }

    #[test]
    fn design_clocks_select_every_tick_and_hold_edits_until_their_frame() {
        fn check<const HZ: usize, const WET: usize>(host: usize) {
            let rate = host as f64;
            let mut cached = Bridge::<usize, HZ, WET>::prepared(crate::Preparation::new(rate));
            let mut direct = Bridge::<usize, HZ, WET>::default();
            cached.start_at_zero(rate);
            direct.start_at_zero(rate);
            let delay = cached.source.delay;

            let mut ticks = 0;
            for i in 0..4096 {
                let x = [(i as f64 * 0.7).sin(), (i as f64 * 1.3).cos()];
                let mut step = cached.capture(x, x, i);
                assert_eq!(step, direct.capture(x, x, i));
                while let Some((sample, frame)) = step {
                    assert_eq!(frame, ticks * host / HZ, "host {host} tick {ticks}");
                    assert_eq!(i, delay + (ticks * host).div_ceil(HZ));
                    cached.push(sample);
                    direct.push(sample);
                    ticks += 1;
                    step = cached.next();
                    assert_eq!(step, direct.next());
                }
                assert_eq!(cached.frame(), direct.frame());
            }
            assert_eq!(ticks, (4095 - delay) * HZ / host + 1);
        }
        for host in [
            44100, 44101, 48000, 88200, 96000, 96001, 132300, 176400, 191999, 192000,
        ] {
            check::<44100, 64>(host);
            check::<48000, 128>(host);
            check::<96000, 128>(host);
            check::<192000, 256>(host);
        }
    }

    #[test]
    fn a_divider_keeps_the_first_polarity_across_fractional_brackets() {
        // At 48 kHz many consecutive design ticks share the same
        // intervening host frame. At 96 kHz an interval can cover two.
        // Neither the loud step nor its faint leading sample changes sign.
        let mut bridge = Parallel::default();
        for rate in [44101., 47952.048, 48000., 66150., 88200., 96000., 192000.] {
            let wait = full_window_latency(rate) as usize / 2;
            for onset in 0..160 {
                bridge.reset();
                bridge.start_at_zero(rate);
                let mut seen = false;
                let mut ticks = 0;
                for i in 0..onset + wait + 16 {
                    let x = match i.cmp(&onset) {
                        std::cmp::Ordering::Less => 0.,
                        std::cmp::Ordering::Equal => 0.001,
                        std::cmp::Ordering::Greater => 0.5,
                    };
                    if let Some((frame, ())) = bridge.capture([x, -x], [0.; 2], ()) {
                        let [l, r] = bridge.divider_input(frame);
                        // The first contributing bracket includes the
                        // host frame to the right of the design instant.
                        let right = (f64::from(ticks) * rate / 44100.).ceil() as usize;
                        ticks += 1;
                        if right < onset {
                            assert_eq!([l, r], [0.; 2], "{rate} Hz, onset {onset}, {i}");
                        } else {
                            assert!(l > 0. && r < 0., "{rate} Hz, onset {onset}, {i}: {l}, {r}");
                            seen = true;
                        }
                    }
                }
                assert!(seen);
            }
        }
    }

    #[test]
    fn a_digital_gap_needs_more_than_a_zero_crossing() {
        for rate in [
            44101usize, 48000, 88199, 88200, 88201, 96000, 132299, 132301, 176399, 176401, 192000,
        ] {
            let mut src = Parallel::default();
            src.start_at_zero(rate as f64);
            let mut ticks = 0;
            let mut impulses = [false; 48];
            for i in 0..2048 {
                // Isolated zero crossings in a fade on the left, wide
                // gaps with sub-ULP residue between impulses on the right.
                let x = if i % 2 == 0 {
                    f64::EPSILON * 2048. / f64::from(i + 1)
                } else {
                    0.
                };
                let y = if i % 37 == 2 { 1. } else { 1e-21 };
                if src.capture([x, y], [0.; 2], ()).is_none() {
                    continue;
                }
                let [left, right] = src.silent_interval();
                assert!(!left, "fade muted at {rate} Hz tick {ticks}");
                // Express the exact sample times in integer units.
                let now = ticks * rate;
                let period = 37 * 44100;
                let nearest = (now + period / 2 - 2 * 44100) / period;
                let distance = now.abs_diff((2 + nearest * 37) * 44100);
                assert_eq!(
                    right,
                    2 * distance > rate.max(88200),
                    "{rate} Hz tick {ticks}"
                );
                if !right && nearest < impulses.len() {
                    impulses[nearest] = true;
                }
                ticks += 1;
            }
            assert!(impulses.into_iter().all(|heard| heard));
        }
    }

    #[test]
    fn aligned_impulses_do_not_wake_the_filter_on_rounding_noise() {
        for rate in [48000., 88200., 96000., 176400., 192000.] {
            let mut converter = Parallel::default();
            converter.configure(rate);
            // Both clocks reach an integral phase every 10 ms. Choose
            // the host frame whose delayed center lands on that phase.
            let instant = (rate / 100.) as usize;
            let input = instant - converter.source.delay;
            let mut nonzero = 0;
            for i in 0..2 * instant {
                let pulse = if i == input { [1., -1.] } else { [0.; 2] };
                if let Some((frame, ())) = converter.capture(pulse, [0.; 2], ())
                    && frame != [0.; 2]
                {
                    assert_eq!(i, instant, "{rate}: {frame:?}");
                    assert!(frame[0] > 0.2 && frame[0] == -frame[1]);
                    nonzero += 1;
                }
            }
            assert_eq!(nonzero, 1);
        }
        // Preserve tiny, real fractional offsets on both sides.
        let (before, after) = (1. - 1e-10, 1. + 1e-10);
        let kernel = Window::new(false);
        assert!(coefficient(&kernel, before) > 0.);
        assert!(coefficient(&kernel, after) < 0.);
    }

    #[test]
    fn grouped_analysis_matches_the_scalar_clock_at_every_block_boundary() {
        fn check<const HZ: usize>(high_gain: bool) {
            for host in HOST_RATES.into_iter().filter(|&host| host > HZ) {
                let rate = host as f64;
                let clock = crate::Preparation::new(rate);
                let make = || Bridge::<usize, HZ, 128, 0>::fixed(high_gain, clock);
                let (mut grouped, mut scalar) = (make(), make());
                grouped.configure(rate);
                scalar.configure(rate);
                grouped.prime(usize::MAX);
                scalar.prime(usize::MAX);
                let down = &grouped.source.tables.bank.as_ref().unwrap().down;
                if down.width == 0 {
                    continue;
                }
                // An arbitrary host callback can start at any reachable
                // phase, including partway through a design interval.
                for phase in (0..host).step_by(HZ / down.rows.len()) {
                    for len in [1, 2, 3, 4, 5, 7, 8, 9, 11, 16, 17, 31, 32] {
                        grouped.source.phase = phase as f64;
                        scalar.source.phase = phase as f64;
                        let input = |i: usize| {
                            let t = (i + phase) as f64;
                            if i % 7 < 2 {
                                [-0., 0.]
                            } else {
                                [(t * 0.27).sin(), (t * 0.77).cos()]
                            }
                        };
                        let samples: [Frame; 32] = std::array::from_fn(input);
                        let mut left = samples.map(|x| x[0]);
                        let mut right = samples.map(|x| x[1]);
                        let (mut a, mut b) = ([0.; 32], [0.; 32]);
                        let (mut times, mut end) = ([0.; 32], [0; 32]);
                        assert!(grouped.analyze_down(
                            [&mut left[..len], &mut right[..len]],
                            [&mut a[..len], &mut b[..len]],
                            &mut times[..len],
                            &mut end[..len],
                            |x| (x, x),
                        ));
                        let mut ticks = 0;
                        for i in 0..len {
                            grouped.receive(times[i], None, i);
                            let expected = scalar.capture(samples[i], samples[i], i);
                            assert_eq!(times[i], scalar.phase());
                            assert_eq!(end[i], ticks + usize::from(expected.is_some()));
                            if let Some((frame, control)) = expected {
                                assert_eq!(
                                    [a[ticks], b[ticks]].map(f64::to_bits),
                                    frame.map(f64::to_bits)
                                );
                                assert_eq!(grouped.parameters(), control);
                                assert_eq!(
                                    grouped.divider_input(frame),
                                    scalar.divider_input(frame)
                                );
                                assert_eq!(grouped.silent_interval(), scalar.silent_interval());
                                ticks += 1;
                            }
                        }
                        assert_eq!(grouped.source.host, scalar.source.host);
                        assert_eq!(grouped.source.input.0, scalar.source.input.0);
                    }
                }
            }
        }
        check::<44100>(false);
        check::<44100>(true);
        check::<48000>(false);
        check::<96000>(false);
    }

    #[test]
    fn doubled_clock_midpoints_match_scalar_reads_through_wraps() {
        fn check<const HZ: usize, const WET: usize>() {
            let rate = HZ as f64 * 0.5;
            // Host rates within four ulps of an exact millihertz are
            // already canonicalized by Preparation and the block input.
            for distance in [0, 1, 4, 5, 6, 1024] {
                for neighbor in [rate.to_bits() - distance, rate.to_bits() + distance] {
                    let clock = crate::Preparation::new(f64::from_bits(neighbor));
                    let mut probe = Bridge::<usize, HZ, WET>::prepared(clock);
                    probe.start_at_zero(clock.rate().unwrap());
                    assert_eq!(probe.doubled(), distance <= 4);
                }
            }
            let mut grouped = Bridge::<usize, HZ, WET>::prepared(crate::Preparation::new(rate));
            let mut scalar = Bridge::<usize, HZ, WET>::default();
            for _ in 0..2 {
                grouped.reset();
                scalar.reset();
                grouped.start_at_zero(rate);
                scalar.start_at_zero(rate);
                let sample = |i: usize| match i % 23 {
                    0 => [-0., 0.],
                    1 => [3., -2.],
                    _ => [(i as f64 * 0.31).sin(), (i as f64 * 1.57).cos()],
                };
                let first = grouped.source.delay + 1;
                for i in 0..first {
                    let x = sample(i);
                    assert_eq!(grouped.capture(x, x, i), scalar.capture(x, x, i));
                }
                for i in (first..first + 512).step_by(4) {
                    assert!(grouped.paired());
                    let frames = grouped.midpoints::<4>(0, 4, |j| sample(i + j));
                    for (j, frame) in frames.into_iter().enumerate() {
                        let x = sample(i + j);
                        let bits = |(v, k): (Frame, usize)| (v.map(f64::to_bits), k);
                        let midpoint = grouped.capture_ready(x, Some(x), i + j, Some(frame));
                        assert_eq!(midpoint.map(bits), scalar.capture(x, x, i + j).map(bits));
                        assert_eq!(grouped.next().map(bits), scalar.next().map(bits));
                        assert!(grouped.next().is_none());
                    }
                }
            }
        }
        check::<96000, 128>();
        check::<192000, 256>();
    }

    #[test]
    fn paired_returns_match_individual_pushes_through_wrap_and_lookahead() {
        fn check<const HZ: usize, const WET: usize, const LANES: usize>() {
            let rate = HZ as f64 / 2.;
            let make = || {
                let mut clock = Bridge::<(), HZ, WET, 0>::prepared(crate::Preparation::new(rate));
                clock.start_at_zero(rate);
                for _ in 0..=RADIUS {
                    let mut tick = clock.capture([0.; 2], [0.; 2], ());
                    while let Some((input, ())) = tick {
                        clock.push(input);
                        tick = clock.next();
                    }
                }
                assert!(clock.paired());
                clock
            };
            let mut paired = make();
            let mut reference = make();
            let (_, offset) = super::super::alignment::<HZ, 1>(rate);
            for i in 0..157 {
                let count = i % LANES + 1;
                let shifted = i % 3 == 0;
                let at = |j: usize| {
                    assert!(j < 2 * count);
                    let t = (2 * LANES * i + j) as f64;
                    if j == 2 {
                        [-0., 0.]
                    } else {
                        [(t * 0.37).sin(), (t * 0.13).cos()]
                    }
                };
                let actual = paired.reconstruct_pairs::<LANES>(count, shifted, at);
                for (j, frame) in actual.into_iter().take(count).enumerate() {
                    reference.push(at(2 * j));
                    reference.push(at(2 * j + 1));
                    let expected = reference.reconstruct(0., if shifted { offset } else { 0. });
                    assert_eq!(frame.map(f64::to_bits), expected.map(f64::to_bits));
                }
                assert_eq!(paired.wet.tick, reference.wet.tick);
            }
        }
        check::<96000, 128, 1>();
        check::<96000, 128, 4>();
        check::<96000, 128, 8>();
        check::<192000, 256, 1>();
        check::<192000, 256, 4>();
        check::<192000, 256, 8>();
    }

    #[test]
    fn grouped_returns_match_individual_reads_at_every_phase() {
        fn check<const HZ: usize, const WET: usize, const LEN: usize>(
            high_gain: bool,
            lookahead: bool,
        ) {
            for host in HOST_RATES.into_iter().filter(|&h| h != HZ) {
                let rate = host as f64;
                let mut clock =
                    Bridge::<(), HZ, WET, 0>::fixed(high_gain, crate::Preparation::new(rate));
                clock.start_at_zero(rate);
                let offset = if lookahead {
                    super::super::alignment::<HZ, 1>(rate).1
                } else {
                    0.
                };
                if LEN == 8 && clock.return_lanes(offset) < 8 {
                    continue;
                }
                let mut times = [0.; LEN];
                let mut counts = [0; LEN];
                let mut expected = [[0; 2]; LEN];
                let mut ticks = 0;
                // All phase periods are at most 640 frames. Cover
                // pre-roll, a complete period and history wrap.
                for i in 0..1024 {
                    let mut output = clock.capture([0.; 2], [0.; 2], ());
                    while output.is_some() {
                        let t = ticks as f64;
                        clock.push(if ticks % 13 == 0 {
                            [-0., 0.]
                        } else {
                            [(t * 0.7).sin(), (t * 0.3).cos()]
                        });
                        ticks += 1;
                        output = clock.next();
                    }
                    times.rotate_left(1);
                    counts.rotate_left(1);
                    expected.rotate_left(1);
                    times[LEN - 1] = clock.phase();
                    counts[LEN - 1] = ticks;
                    expected[LEN - 1] = clock.reconstruct(clock.phase(), offset).map(f64::to_bits);
                    if i >= LEN - 1 {
                        let lag = counts.map(|before| ticks - before);
                        let result = clock.reconstruct_group::<LEN>(times, lag, offset);
                        assert_eq!(
                            result.map(|frame| frame.map(f64::to_bits)),
                            expected,
                            "{HZ} at {rate}, frame {i}"
                        );
                    }
                }
            }
        }
        for lookahead in [false, true] {
            check::<44100, 64, 4>(false, lookahead);
            check::<48000, 64, 4>(false, lookahead);
            check::<96000, 128, 4>(false, lookahead);
            check::<192000, 256, 4>(false, lookahead);
            check::<44100, 64, 8>(false, lookahead);
            check::<48000, 64, 8>(false, lookahead);
            check::<96000, 128, 8>(false, lookahead);
            check::<192000, 256, 8>(false, lookahead);
            check::<44100, 64, 8>(true, lookahead);
        }
    }

    #[test]
    fn half_band_skips_only_exact_zeros_in_both_directions() {
        fn check<const RETURN: bool>(rows: &Rows) {
            assert!(rows.half_band);
            assert_eq!(rows.rows.len(), 1);
            let row = &rows.rows[0];
            let start = row.base as usize;
            let taps = &rows.gains[start..start + row.count as usize];
            assert!(taps[taps.len() / 2] != 0.);
            let lag = [6, 4, 2, 0];
            let head = 2usize;
            for age in 0..HOST {
                let mut history = [[0.; 2]; HOST];
                history[head.wrapping_sub(age) & (HOST - 1)] = [1., -0.75];
                let actual = rows.read_group::<HOST, 4, RETURN>(&history, head, [0; 4], lag);
                for (i, &offset) in lag.iter().enumerate() {
                    let end = head.wrapping_sub(offset);
                    // Both the single and grouped reads skip the zero taps.
                    // Compare them against the full, unsparsified dot product.
                    let expected = Rows::dot::<HOST, false>(
                        &history,
                        end.wrapping_sub(row.offset as usize),
                        taps,
                    )
                    .map(|v| v / row.sum);
                    let scalar = rows.read(&history, end, 0);
                    assert_eq!(scalar.map(f64::to_bits), expected.map(f64::to_bits));
                    assert_eq!(actual[i].map(f64::to_bits), expected.map(f64::to_bits));
                }
            }
        }
        let grid = Window::empty(false);
        check::<false>(&Bank::build::<44100>(&grid, 88200, Direction::Both).down);
        check::<false>(&Bank::build::<44100>(&Window::empty(true), 88200, Direction::Both).down);
        check::<true>(&Bank::build::<96000>(&grid, 48000, Direction::Both).up);
        let triple = Bank::build::<44100>(&grid, 132300, Direction::Both);
        assert!(!triple.down.half_band);
        assert!(!triple.up.half_band);
    }

    #[test]
    fn grouped_windows_cover_every_tap_through_preroll_and_wrap() {
        fn check<const HZ: usize>(window: &Window, history: &[Frame; HOST]) {
            for host in HOST_RATES.into_iter().filter(|&host| host != HZ) {
                let bank = Bank::build::<HZ>(window, host, Direction::Both);
                if bank.down.width != 0 {
                    for first in 0..bank.down.rows.len() {
                        let last = ((first + 3) * host).div_ceil(HZ);
                        let ticks: [_; 4] =
                            std::array::from_fn(|i| ((first + i) * host).div_ceil(HZ));
                        let ids = std::array::from_fn(|i| {
                            bank.row((ticks[i] * HZ - (first + i) * host) as f64)
                        });
                        let lag = ticks.map(|t| last - t);
                        let grouped = bank
                            .down
                            .read_group::<HOST, 4, false>(history, first, ids, lag);
                        for i in 0..4 {
                            assert_eq!(
                                grouped[i],
                                bank.down.read(history, first.wrapping_sub(lag[i]), ids[i])
                            );
                        }
                    }
                }
                // Include every way the first live tick can fall within
                // a group while the delayed clock is starting.
                for first in 0..bank.up.rows.len() + 4 {
                    let ticks: [_; 4] = std::array::from_fn(|i| {
                        (first + i).checked_sub(4).map_or(0, |j| 1 + j * HZ / host)
                    });
                    let ids = std::array::from_fn(|i| {
                        let phase = (first + i)
                            .checked_sub(4)
                            .map_or(host.saturating_sub(HZ), |j| j * HZ % host);
                        bank.row(phase as f64)
                    });
                    let lag = ticks.map(|t| ticks[3] - t);
                    let grouped = bank
                        .up
                        .read_group::<HOST, 4, true>(history, first, ids, lag);
                    for i in 0..4 {
                        assert_eq!(
                            grouped[i],
                            bank.up.read(history, first.wrapping_sub(lag[i]), ids[i])
                        );
                    }
                }
            }
        }
        let history: [Frame; HOST] =
            std::array::from_fn(|i| [(i as f64 * 0.73).sin(), (i as f64 * 1.37).cos()]);
        let window = Window::new(false);
        check::<44100>(&window, &history);
        check::<48000>(&window, &history);
        check::<96000>(&window, &history);
        check::<192000>(&window, &history);
        check::<44100>(&Window::new(true), &history);
    }

    #[test]
    fn mirrored_analysis_uses_the_original_tap_order_and_normalization() {
        let window = Window::new(false);
        let input: [Frame; 64] =
            std::array::from_fn(|i| [(i as f64 * 0.73).sin(), (i as f64 * 1.37).cos()]);
        let bank = Bank::build::<96000>(&window, 44100, Direction::Both);
        let phases = bank.down.rows.len();
        assert!(bank.down.gains.len() < (phases / 2 + 2) * (2 * RADIUS));
        for (i, row) in bank.down.rows.iter().enumerate() {
            let phase = (i * 300) as f64;
            let (count, step, start) = analysis_window::<96000>(RADIUS, bank.rate, phase);
            let expected = interpolate(
                &input,
                i & 63,
                (0..count).map(|j| coefficient(&window, j as f64 * step - start)),
            );
            assert_eq!(bank.down.read(&input, i & 63, i), expected);
            assert_eq!(row.offset & Row::REVERSED != 0, i > phases / 2);
        }
    }

    #[test]
    fn cached_phases_and_controls_match_the_continuous_window() {
        for rate in [44100., 48000., 88200., 96000., 132300., 176400., 192000.] {
            let mut cached = Parallel::prepared(crate::Preparation::new(rate));
            let mut direct = Parallel::default();
            cached.configure(rate);
            direct.configure(rate);
            let mut ticks = 0;
            for frame in 0..4096usize {
                let input = [(frame as f64 * 0.7).sin(), (frame as f64 * 1.3).cos()];
                let step = cached.capture(input, input, frame);
                assert_eq!(step, direct.capture(input, input, frame));
                if let Some((x, settings)) = step {
                    let time = (f64::from(ticks) * rate / WetClock::BASE) as usize;
                    assert_eq!(settings, time.saturating_sub(cached.source.delay));
                    cached.push(x);
                    direct.push(x);
                    ticks += 1;
                }
                assert_eq!(cached.frame(), direct.frame());
            }
        }
    }

    #[test]
    fn the_wet_and_unfiltered_paths_match_in_phase_and_gain() {
        for rate in [44100., 48000., 88199., 96000.25, 132300., 176400., 192000.] {
            let mut src = Parallel::default();
            src.configure(rate);
            let delay = full_window_latency(rate) as usize;
            let signal = |n: usize| [5070., 18170.].map(|hz| (TAU * hz * n as f64 / rate).sin());
            for i in 0..4096usize {
                let input = signal(i);
                if let Some((sample, ())) = src.capture(input, input, ()) {
                    src.push(sample);
                }
                let (wet, dry) = src.frame();
                assert_eq!(dry, i.checked_sub(delay).map_or([0.; 2], signal));
                if i >= 2 * delay {
                    for (x, y) in wet.into_iter().zip(dry) {
                        assert!((x - y).abs() < 0.001, "{rate} Hz at {i}: wet {x} dry {y}");
                    }
                }
            }
        }
    }

    #[test]
    fn ultrasonic_input_does_not_fold_into_the_treble_band() {
        for rate in [88199., 96000., 192000.] {
            let mut src = Parallel::default();
            src.configure(rate);
            let mut peak = 0_f64;
            for i in 0..4096 {
                let input = [(TAU * 30000. * f64::from(i) / rate).sin(); 2];
                if let Some((sample, ())) = src.capture(input, input, ()) {
                    if i >= 512 {
                        peak = peak.max(sample[0].abs());
                    }
                    src.push(sample);
                }
            }
            assert!(peak < 0.0001, "{rate} Hz alias {peak}");
        }
    }
}
