//! Band-limited conversion for a correction that mixes with the original.
//! A different delay in the dry path could turn a boost into a notch.
use super::WetClock;
use std::{f64::consts::PI, sync::OnceLock};

type Frame = [f64; 2];
const RADIUS: usize = 24;
const PHASES: usize = 1024;
const HOST: usize = 256;
const WET: usize = 64;

/// Each half waits for the full window. At 192 kHz that is 105 host
/// frames per side. At the original rate there is no conversion or delay.
pub fn parallel_latency(rate: f64) -> u32 {
    if rate <= WetClock::BASE {
        return 0;
    }
    let half = (RADIUS as f64 * rate / WetClock::BASE).ceil() as usize;
    (2 * half.min(HOST / 2 - 2)) as u32
}

// Prepared once before the first render. The audio callback only reads
// this table, including when the host reconfigures the sample rate.
fn window() -> &'static [f64] {
    static TABLE: OnceLock<Box<[f64]>> = OnceLock::new();
    TABLE.get_or_init(|| {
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

#[derive(Debug)]
pub struct Parallel<T> {
    source: Analysis,
    dry: [Frame; HOST],
    settings: [Option<T>; HOST / 2],
    wet: Synthesis,
    initial: Option<T>,
}

impl<T: Copy> Default for Parallel<T> {
    fn default() -> Self {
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
struct Analysis<const N: usize = HOST> {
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

impl<const N: usize> Default for Analysis<N> {
    fn default() -> Self {
        Self {
            kernel: window(),
            tables: Bank::shared(),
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
    fn shared() -> &'static [Self] {
        static BANKS: OnceLock<Vec<Bank>> = OnceLock::new();
        BANKS.get_or_init(|| {
            let kernel = window();
            [
                (48_000, 300),
                (88_200, 44_100),
                (96_000, 300),
                (132_300, 44_100),
                (176_400, 44_100),
                (192_000, 300),
            ]
            .map(|(rate, unit)| {
                let rate = f64::from(rate);
                let delay = parallel_latency(rate) as usize / 2;
                let spacing = WetClock::BASE / rate;
                let center = delay as f64 * spacing;
                let down = (0..44_100 / unit)
                    .flat_map(|row| {
                        let start = center + (row * unit) as f64 / rate;
                        (0..2 * delay + 2)
                            .map(move |i| coefficient(kernel, i as f64 * spacing - start))
                    })
                    .collect();
                let up = (0..rate as usize / unit)
                    .flat_map(|row| {
                        let start = (delay as f64 * WetClock::BASE - (row * unit) as f64) / rate;
                        (0..2 * RADIUS + 2).map(move |i| coefficient(kernel, i as f64 - start))
                    })
                    .collect();
                Self {
                    rate,
                    unit,
                    down,
                    up,
                }
            })
            .into()
        })
    }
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

impl<const N: usize> Analysis<N> {
    fn configure(&mut self, rate: f64) {
        if self.rate != 0. {
            self.input.fill([0.; 2]);
        }
        self.rate = rate;
        self.table = self.tables.iter().find(|bank| bank.rate == rate);
        self.delay = parallel_latency(rate) as usize / 2;
        self.phase = rate - WetClock::BASE;
    }

    #[inline]
    fn tick(&mut self) -> bool {
        if self.wait > 0 {
            self.wait -= 1;
            return false;
        }
        self.phase += WetClock::BASE;
        if self.phase < self.rate {
            return false;
        }
        self.phase -= self.rate;
        true
    }
}

impl Analysis {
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
        let taps = self.delay * 2 + 2;
        if let Some(table) = self.table {
            let start = self.phase as usize / table.unit * taps;
            interpolate(
                &self.input,
                self.host,
                table.down[start..start + taps].iter().copied(),
            )
        } else {
            let spacing = WetClock::BASE / self.rate;
            let center = self.delay as f64 * spacing + self.phase / self.rate;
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

impl<T: Copy> Parallel<T> {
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
        let initial = *self.initial.get_or_insert(controls);
        let sample = self.source.sample()?;
        let age = self.source.delay + usize::from(self.source.phase > 0.);
        let params =
            self.settings[self.source.host.wrapping_sub(age) & (HOST / 2 - 1)].unwrap_or(initial);
        Some((sample, params))
    }

    #[inline]
    pub fn push(&mut self, frame: Frame) {
        self.wet.push(frame);
    }

    /// Is the original input silent at the center of this tick?
    /// Use only for zero-crossing logic. The filtered signal can still
    /// contain legitimate energy from a nearby impulse on that channel.
    #[inline]
    pub fn silent_at_tick(&self) -> [bool; 2] {
        let s = &self.source;
        if s.delay == 0 {
            return [false; 2];
        }
        let age = s.delay + usize::from(s.phase > 0.);
        let i = s.host.wrapping_sub(age) & (HOST - 1);
        std::array::from_fn(|ch| s.input[i][ch] == 0. && s.input[(i + 1) & (HOST - 1)][ch] == 0.)
    }

    /// Return the aligned wet and dry pair on each host frame.
    #[inline]
    pub fn frame(&self) -> (Frame, Frame) {
        let dry = self.dry[self.source.host.wrapping_sub(self.source.delay * 2) & (HOST - 1)];
        (self.wet.frame(&self.source), dry)
    }
}

#[derive(Debug)]
struct Synthesis {
    frames: [Frame; WET],
    tick: usize,
}

impl Default for Synthesis {
    fn default() -> Self {
        Self {
            frames: [[0.; 2]; WET],
            tick: 0,
        }
    }
}

impl Synthesis {
    #[inline]
    fn push(&mut self, frame: Frame) {
        self.tick = (self.tick + 1) & (WET - 1);
        self.frames[self.tick] = frame;
    }

    #[inline]
    fn frame<const N: usize>(&self, clock: &Analysis<N>) -> Frame {
        if clock.delay == 0 {
            self.frames[self.tick]
        } else if let Some(table) = clock.table {
            let taps = 2 * RADIUS + 2;
            let start = clock.phase as usize / table.unit * taps;
            interpolate(
                &self.frames,
                self.tick,
                table.up[start..start + taps].iter().copied(),
            )
        } else {
            let center = (clock.delay as f64 * WetClock::BASE - clock.phase) / clock.rate;
            interpolate(
                &self.frames,
                self.tick,
                (0..2 * RADIUS + 2).map(|i| coefficient(clock.kernel, i as f64 - center)),
            )
        }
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
