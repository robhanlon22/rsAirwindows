//! Band-limited conversion for a correction that mixes with the original.
//! A different delay in the dry path could turn a boost into a notch.
#[cfg(test)]
use super::WetClock;
use std::{
    f64::consts::PI,
    sync::{Mutex, OnceLock},
};

type Frame = [f64; 2];
const RADIUS: usize = 24;
const PHASES: usize = 1024;
pub(super) const HOST: usize = 256;

/// Each half waits for the full window. At 192 kHz that is 105 host
/// frames per side. At the original rate there is no conversion or delay.
pub fn parallel_latency(rate: f64) -> u32 {
    latency::<44100>(rate)
}

/// Sum of the two group delays in host frames. For an interpolating
/// input both filters have a radius of 24 *host* frames. At higher
/// host rates it is 24 *design* frames, rounded up on the host grid.
pub fn latency<const HZ: usize>(rate: f64) -> u32 {
    const {
        assert!(matches!(HZ, 44100 | 48000 | 96000 | 192000));
    }
    if rate == HZ as f64 {
        return 0;
    }
    // On the slower host the radius is already an integer in host samples.
    // Multiplying and dividing by a fractional rate can round it up to 25.
    let half = if rate < HZ as f64 {
        RADIUS
    } else {
        (RADIUS as f64 * rate / HZ as f64).ceil() as usize
    };
    (2 * half.min(HOST / 2 - 2)) as u32
}

// A contended OnceLock waits through the Rust thread-local runtime. In a
// process with hundreds of independently loaded macOS plug-ins that wait
// can abort in dyld. Serialize *construction* before entering OnceLock.
// Reset and rate changes only read the initialized value, with no mutex.
struct Table<T> {
    data: OnceLock<T>,
    setup: Mutex<()>,
}

impl<T> Table<T> {
    const fn new() -> Self {
        Self {
            data: OnceLock::new(),
            setup: Mutex::new(()),
        }
    }

    fn load(&self, build: impl FnOnce() -> T) -> &T {
        if let Some(data) = self.data.get() {
            return data;
        }
        let _setup = self
            .setup
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.data.get_or_init(build)
    }
}

// Prepared once before the first render. The audio callback only reads
// this table, including when the host reconfigures the sample rate.
fn window() -> &'static [f64] {
    static TABLE: Table<Box<[f64]>> = Table::new();
    TABLE.load(|| {
        (0..=PHASES * RADIUS + 1)
            .map(|i| {
                if i == 0 {
                    return 1.;
                }
                if i >= PHASES * RADIUS {
                    return 0.;
                }
                let x = PI * i as f64 / PHASES as f64;
                let angle = x / RADIUS as f64;
                x.sin() / x * (0.42 + 0.5 * angle.cos() + 0.08 * (2. * angle).cos())
            })
            .collect()
    })
}

pub type Parallel<T> = Bridge<T, 44100>;

#[derive(Debug)]
pub struct Bridge<T, const HZ: usize, const WET: usize = 128> {
    source: Analysis<HOST, HZ>,
    dry: [Frame; HOST],
    settings: [Option<T>; HOST / 2],
    wet: Synthesis<WET>,
    initial: Option<T>,
}

impl<T: Copy, const HZ: usize, const WET: usize> Default for Bridge<T, HZ, WET> {
    fn default() -> Self {
        // The return window spans 2 × 24 design periods at or below
        // the host clock. Only the 192 kHz path needs a 256-frame ring.
        const {
            assert!(WET.is_power_of_two());
            assert!(WET >= (2 * RADIUS * HZ).div_ceil(44100) + 2);
        }
        Self {
            source: Analysis::default(),
            dry: [[0.; 2]; HOST],
            settings: [None; HOST / 2],
            wet: Synthesis::default(),
            initial: None,
        }
    }
}

// The dry, wet and control histories only belong to the parallel path.
// Detector-only processors reuse the input clock and coefficient tables.
#[derive(Debug)]
struct Analysis<const N: usize = HOST, const HZ: usize = 44100> {
    kernel: &'static [f64],
    tables: &'static [Bank],
    table: Option<&'static Bank>,
    input: [Frame; N],
    host: usize,
    rate: f64,
    delay: usize,
    wait: usize,
    phase: f64,
}

impl<const N: usize, const HZ: usize> Default for Analysis<N, HZ> {
    fn default() -> Self {
        Self {
            kernel: window(),
            tables: Bank::shared::<HZ>(),
            table: None,
            input: [[0.; 2]; N],
            host: 0,
            rate: 0.,
            delay: 0,
            wait: 0,
            phase: 0.,
        }
    }
}

fn coefficient(kernel: &[f64], position: f64) -> f64 {
    // A nonzero sinc root must cancel exactly. After an integral
    // phase wrap, a few ulps of error in the window center can otherwise
    // open a silent detector before the impulse that should trigger it.
    let root = position.round();
    if root != 0. && (position - root).abs() <= 64. * f64::EPSILON {
        return 0.;
    }
    let position = position.abs() * PHASES as f64;
    if position >= (PHASES * RADIUS) as f64 {
        return 0.;
    }
    let index = position as usize;
    let fraction = position - index as f64;
    kernel[index] + fraction * (kernel[index + 1] - kernel[index])
}

// All phases repeat after at most 640 host samples at common rates.
// Cache just those distinct rows, shared between instances. For arbitrary
// host rates evaluate the same kernel without allocating on a rate change.
#[derive(Debug)]
struct Bank {
    rate: f64,
    unit: usize,
    down: Box<[f64]>,
    up: Box<[f64]>,
}

impl Bank {
    fn shared<const HZ: usize>() -> &'static [Self] {
        // A static in a generic function is shared across all instantiations.
        // Keep a separate cache for each design grid.
        static LEGACY: Table<Vec<Bank>> = Table::new();
        static STUDIO: Table<Vec<Bank>> = Table::new();
        static DOUBLE: Table<Vec<Bank>> = Table::new();
        static QUAD: Table<Vec<Bank>> = Table::new();
        let banks = match HZ {
            44100 => &LEGACY,
            48000 => &STUDIO,
            96000 => &DOUBLE,
            192000 => &QUAD,
            _ => unreachable!(),
        };
        banks.load(|| {
            let kernel = window();
            [44100usize, 48000, 88200, 96000, 132300, 176400, 192000]
                .into_iter()
                .filter(|&rate| rate != HZ)
                .map(|host| {
                    let (mut unit, mut remainder) = (host, HZ);
                    while remainder != 0 {
                        (unit, remainder) = (remainder, unit % remainder);
                    }
                    let rate = host as f64;
                    let delay = latency::<HZ>(rate) as usize / 2;
                    let down = (0..HZ / unit)
                        .flat_map(|row| {
                            let (count, step, start) =
                                analysis_window::<HZ>(delay, rate, (row * unit) as f64);
                            (0..count).map(move |i| coefficient(kernel, i as f64 * step - start))
                        })
                        .collect();
                    let up = (0..host / unit)
                        .flat_map(|row| {
                            let (count, step, start) =
                                synthesis_window::<HZ>(delay, rate, (row * unit) as f64);
                            (0..count).map(move |i| coefficient(kernel, i as f64 * step - start))
                        })
                        .collect();
                    Self {
                        rate,
                        unit,
                        down,
                        up,
                    }
                })
                .collect()
        })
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

fn synthesis_window<const HZ: usize>(half: usize, host: f64, phase: f64) -> (usize, f64, f64) {
    let step = host.min(HZ as f64) / HZ as f64;
    let center = (half as f64 * HZ as f64 - phase) / host * step;
    let taps = (2. * RADIUS as f64 / step).ceil() as usize + 2;
    (taps, step, center)
}

#[inline]
fn interpolate<const N: usize>(
    history: &[Frame; N],
    head: usize,
    weights: impl Iterator<Item = f64>,
) -> Frame {
    let mut sum = [0.; 2];
    let mut weight = 0.;
    for (age, gain) in weights.enumerate() {
        let frame = history[head.wrapping_sub(age) & (N - 1)];
        sum[0] += frame[0] * gain;
        sum[1] += frame[1] * gain;
        weight += gain;
    }
    sum.map(|v| v / weight)
}

impl<const N: usize, const HZ: usize> Analysis<N, HZ> {
    fn configure(&mut self, rate: f64) {
        if self.rate != 0. {
            self.input.fill([0.; 2]);
        }
        self.rate = rate;
        self.table = self.tables.iter().find(|bank| bank.rate == rate);
        self.delay = latency::<HZ>(rate) as usize / 2;
        self.phase = rate - HZ as f64;
    }

    #[inline]
    fn tick(&mut self) -> bool {
        if self.wait > 0 {
            self.wait -= 1;
            return false;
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
        let (taps, spacing, center) = analysis_window::<HZ>(self.delay, self.rate, self.phase);
        if let Some(table) = self.table {
            let start = self.phase as usize / table.unit * taps;
            interpolate(
                &self.input,
                self.host,
                table.down[start..start + taps].iter().copied(),
            )
        } else {
            interpolate(
                &self.input,
                self.host,
                (0..taps).map(|i| coefficient(self.kernel, i as f64 * spacing - center)),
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
            source.wait = source.delay;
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
        parallel_latency(rate) / 2 + (rate / 44100.).ceil() as u32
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

impl<T: Copy, const HZ: usize, const WET: usize> Bridge<T, HZ, WET> {
    pub(super) fn rate(&self) -> f64 {
        self.source.rate
    }

    pub fn configure(&mut self, rate: f64) {
        if self.source.rate == rate {
            return;
        }
        if self.source.rate != 0. {
            self.wet = Synthesis::default();
            self.dry.fill([0.; 2]);
            self.settings.fill(None);
            self.initial = None;
        }
        self.source.configure(rate);
    }

    /// Count the first design sample at t=0. A fractional pre-roll
    /// changes the polarity of a divider or consumes a random draw.
    pub fn start_at_zero(&mut self, rate: f64) {
        if rate != self.source.rate {
            self.configure(rate);
            self.source.wait = self.source.delay;
        }
    }

    pub(super) fn prime(&mut self, controls: T) {
        // Use the first active settings for the leading part of the
        // analysis window. The native foreground has its own history.
        self.initial = Some(controls);
        self.settings.fill(Some(controls));
    }

    /// The center of the input window selects the controls. An edit on
    /// the next host frame must never affect an earlier design tick.
    #[inline]
    pub fn capture(&mut self, input: Frame, dry: Frame, controls: T) -> Option<(Frame, T)> {
        if self.source.delay == 0 {
            self.dry[self.source.host] = dry;
            return Some((input, controls));
        }
        self.source.record(input);
        self.dry[self.source.host] = dry;
        self.settings[self.source.host & (HOST / 2 - 1)] = Some(controls);
        self.initial.get_or_insert(controls);
        let sample = self.source.sample()?;
        Some((sample, self.parameters()))
    }

    /// A host frame can cover several design instants at lower rates.
    #[inline]
    pub(super) fn next(&mut self) -> Option<(Frame, T)> {
        if self.source.wait > 0 || !self.source.next_tick() {
            return None;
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

    fn parameters(&self) -> T {
        let age = self.source.delay + usize::from(self.source.phase > 0.);
        self.settings[self.source.host.wrapping_sub(age) & (HOST / 2 - 1)]
            .or(self.initial)
            .expect("capture records the initial controls")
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
        let width = ((s.phase + s.rate) / HZ as f64).ceil() as usize - fraction;
        std::array::from_fn(|ch| {
            let at = |i| s.input[center.wrapping_sub(i) & (HOST - 1)][ch];
            if at(width) != 0. || at(width + 1) != 0. {
                // After a hard stop a ringing negative lobe must not
                // arm the next half-cycle. Keep isolated zero crossings.
                let next = s.input[center.wrapping_add(1) & (HOST - 1)][ch];
                return if at(0) == 0. && next == 0. {
                    0.
                } else {
                    frame[ch]
                };
            }
            let first = (0..width).rev().map(at).find(|&v| v != 0.).unwrap_or(0.);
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
        (self.source.delay as f64 * HZ as f64 - self.source.phase) / self.source.rate
    }

    pub(super) fn indices(&self) -> (usize, usize) {
        let write = self.source.host;
        (
            write,
            write.wrapping_sub(2 * self.source.delay) & (HOST - 1),
        )
    }

    pub(super) fn direct(&self) -> Frame {
        self.dry[self.indices().1]
    }

    pub(super) fn phase(&self) -> f64 {
        self.source.phase
    }

    #[inline]
    pub(super) fn delayed_direct(&self, frames: usize) -> Frame {
        self.dry[self.indices().1.wrapping_sub(frames) & (HOST - 1)]
    }

    #[inline]
    pub(super) fn reconstruct(&self, phase: f64, offset: f64) -> Frame {
        // A lookahead's direct path can only arrive on a whole host
        // frame. Read the wet return earlier by the fractional excess
        // wait. Moving the head back keeps the table phase in [0,rate).
        let mut tick = self.wet.tick;
        let mut phase = phase - offset;
        if offset != 0. && phase < 0. {
            let frames = (-phase / self.source.rate).ceil();
            phase += frames * self.source.rate;
            tick = tick.wrapping_sub(frames as usize) & (WET - 1);
        }
        self.wet.at(&self.source, phase, tick)
    }
}

#[derive(Debug)]
struct Synthesis<const WET: usize = 128> {
    frames: [Frame; WET],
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

impl<const WET: usize> Synthesis<WET> {
    #[inline]
    fn push(&mut self, frame: Frame) {
        self.tick = (self.tick + 1) & (WET - 1);
        self.frames[self.tick] = frame;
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
        if clock.delay == 0 {
            return self.frames[tick];
        }
        let (taps, step, center) = synthesis_window::<HZ>(clock.delay, clock.rate, phase);
        if let Some(table) = clock.table {
            let start = phase as usize / table.unit * taps;
            interpolate(
                &self.frames,
                tick,
                table.up[start..start + taps].iter().copied(),
            )
        } else {
            interpolate(
                &self.frames,
                tick,
                (0..taps).map(|i| coefficient(clock.kernel, i as f64 * step - center)),
            )
        }
    }
}

/// Reconstruct the signed input with the same timing and bandwidth
/// as the wet output. Apply the detector gain to only the part of the
/// native signal not represented on that grid. This keeps ultrasonic
/// information without leaking dry signal during full gain reduction.
#[derive(Debug, Default)]
pub(crate) struct GainReturn {
    program: Synthesis,
    // At most 25 detector ticks from the center of the return window.
    levels: [f64; 32],
    primed: bool,
}
impl GainReturn {
    pub(crate) fn prepare<T: Copy>(&mut self, clock: &mut Parallel<T>, rate: f64) {
        if clock.rate() != rate {
            clock.start_at_zero(rate);
            *self = Self::default();
        }
    }
    #[inline]
    pub(crate) fn push<T: Copy, const N: usize>(
        &mut self,
        clock: &mut Parallel<T>,
        input: Frame,
        wet: [f64; N],
        gain: f64,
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
        let gain = a + (b - a) * age.fract();
        if gain == 0. {
            return std::array::from_fn(|i| wet[i]);
        }
        let represented = if N == 1 {
            [wet[1], 0.]
        } else {
            self.program.frame(&clock.source)
        };
        std::array::from_fn(|i| wet[i] + gain * (dry[i] - represented[i]))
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
    #[inline]
    pub fn render(&mut self, rate: f64, generate: impl FnOnce() -> Frame) -> Frame {
        if rate != self.clock.rate {
            self.clock.configure(rate);
            self.output = Synthesis::default();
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
    fn slower_fractional_hosts_use_exactly_one_window() {
        for (hz, slower_design) in [(45_454.545_f64, 50), (47_952.048, 54)] {
            for rate in [hz.next_down(), hz, hz.next_up()] {
                assert_eq!(latency::<48000>(rate), 48);
                assert_eq!(latency::<96000>(rate), 48);
                assert_eq!(latency::<192000>(rate), 48);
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
    fn concurrent_activation_publishes_one_table_and_reset_never_locks() {
        use std::sync::{
            Barrier,
            atomic::{AtomicUsize, Ordering},
        };
        let table = Table::new();
        let start = Barrier::new(12);
        let builds = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..12 {
                scope.spawn(|| {
                    start.wait();
                    let coefficients = table.load(|| {
                        builds.fetch_add(1, Ordering::Relaxed);
                        window().to_vec()
                    });
                    assert_eq!(coefficients.as_slice(), window());
                });
            }
        });
        assert_eq!(builds.load(Ordering::Relaxed), 1);
        let _busy = table.setup.lock().unwrap();
        assert_eq!(table.load(|| unreachable!()).as_slice(), window());
    }

    #[test]
    fn detectors_sample_the_same_instants_even_at_fractional_rates() {
        for rate in [44100, 48000, 88199, 88200, 96000, 191999, 192000] {
            let mut clock = super::Detector::default();
            let delay = super::parallel_latency(rate as f64) as usize / 2;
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
    fn design_clocks_select_every_tick_and_hold_edits_until_their_frame() {
        fn check<const HZ: usize, const WET: usize>(host: usize) {
            let rate = host as f64;
            let mut cached = Bridge::<usize, HZ, WET>::default();
            let mut direct = Bridge::<usize, HZ, WET>::default();
            cached.start_at_zero(rate);
            direct.start_at_zero(rate);
            direct.source.table = None;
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
            check::<48000, 128>(host);
            check::<96000, 128>(host);
            check::<192000, 256>(host);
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
        assert!(coefficient(window(), before) > 0.);
        assert!(coefficient(window(), after) < 0.);
    }

    #[test]
    fn cached_phases_and_controls_match_the_continuous_window() {
        for rate in [44100., 48000., 88200., 96000., 132300., 176400., 192000.] {
            let mut cached = Parallel::default();
            let mut direct = Parallel::default();
            cached.configure(rate);
            direct.configure(rate);
            direct.source.table = None;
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
            let delay = parallel_latency(rate) as usize;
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
