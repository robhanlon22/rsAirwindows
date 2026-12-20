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
    kernel: &'static [f64],
    tables: &'static [Bank],
    table: Option<&'static Bank>,
    input: [Frame; HOST],
    dry: [Frame; HOST],
    settings: [Option<T>; HOST / 2],
    wet: [Frame; WET],
    host: usize,
    tick: usize,
    initial: Option<T>,
    rate: f64,
    delay: usize,
    phase: f64,
}

impl<T: Copy> Default for Parallel<T> {
    fn default() -> Self {
        Self {
            kernel: window(),
            tables: Bank::shared(),
            table: None,
            input: [[0.; 2]; HOST],
            dry: [[0.; 2]; HOST],
            settings: [None; HOST / 2],
            wet: [[0.; 2]; WET],
            host: 0,
            tick: 0,
            initial: None,
            rate: 0.,
            delay: 0,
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

impl<T: Copy> Parallel<T> {
    pub fn configure(&mut self, rate: f64) {
        if self.rate == rate {
            return;
        }
        if self.rate != 0. {
            self.input.fill([0.; 2]);
            self.wet.fill([0.; 2]);
            self.dry.fill([0.; 2]);
            self.settings.fill(None);
            self.initial = None;
        }
        self.rate = rate;
        self.table = self.tables.iter().find(|bank| bank.rate == rate);
        self.delay = parallel_latency(rate) as usize / 2;
        self.phase = rate - WetClock::BASE;
    }

    /// The center of the input window selects the controls. An edit on
    /// the next host frame must never affect an earlier design tick.
    #[inline]
    pub fn capture(&mut self, input: Frame, dry: Frame, controls: T) -> Option<(Frame, T)> {
        if self.delay == 0 {
            self.dry[self.host] = dry;
            return Some((input, controls));
        }
        self.host = (self.host + 1) & (HOST - 1);
        self.input[self.host] = input;
        self.dry[self.host] = dry;
        self.settings[self.host & (HOST / 2 - 1)] = Some(controls);
        let initial = *self.initial.get_or_insert(controls);
        self.phase += WetClock::BASE;
        if self.phase < self.rate {
            return None;
        }
        self.phase -= self.rate;
        let age = self.delay + usize::from(self.phase > 0.);
        let params = self.settings[self.host.wrapping_sub(age) & (HOST / 2 - 1)].unwrap_or(initial);
        let taps = self.delay * 2 + 2;
        let sample = if let Some(table) = self.table {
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
        };
        Some((sample, params))
    }

    #[inline]
    pub fn push(&mut self, frame: Frame) {
        self.tick = (self.tick + 1) & (WET - 1);
        self.wet[self.tick] = frame;
    }

    /// Return the aligned wet and dry pair on each host frame.
    #[inline]
    pub fn frame(&self) -> (Frame, Frame) {
        let dry = self.dry[self.host.wrapping_sub(self.delay * 2) & (HOST - 1)];
        let wet = if self.delay == 0 {
            self.wet[self.tick]
        } else if let Some(table) = self.table {
            let taps = 2 * RADIUS + 2;
            let start = self.phase as usize / table.unit * taps;
            interpolate(
                &self.wet,
                self.tick,
                table.up[start..start + taps].iter().copied(),
            )
        } else {
            let center = (self.delay as f64 * WetClock::BASE - self.phase) / self.rate;
            interpolate(
                &self.wet,
                self.tick,
                (0..2 * RADIUS + 2).map(|i| coefficient(self.kernel, i as f64 - center)),
            )
        };
        (wet, dry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn cached_phases_and_controls_match_the_continuous_window() {
        for rate in [44100., 48000., 88200., 96000., 132300., 176400., 192000.] {
            let mut cached = Parallel::default();
            let mut direct = Parallel::default();
            cached.configure(rate);
            direct.configure(rate);
            direct.table = None;
            let mut ticks = 0;
            for frame in 0..4096usize {
                let input = [(frame as f64 * 0.7).sin(), (frame as f64 * 1.3).cos()];
                let step = cached.capture(input, input, frame);
                assert_eq!(step, direct.capture(input, input, frame));
                if let Some((x, settings)) = step {
                    let time = (f64::from(ticks) * rate / WetClock::BASE) as usize;
                    assert_eq!(settings, time.saturating_sub(cached.delay));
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
