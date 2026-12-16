//! Dynamics2 tracks two envelope rates. Dynamics3 and Dynamics4 share a
//! stepped control signal but use different peak detectors and output shaping.
use super::{Dynamics, peak};
use crate::{clip, math};

#[derive(Debug, Default)]
struct History {
    newest: f64,
    middle: f64,
    oldest: f64,
}

impl History {
    fn push(&mut self, value: f64) {
        self.oldest = self.middle;
        self.middle = self.newest;
        self.newest = value;
    }
    fn blend(&self, x: f64) -> f64 {
        let from = self.oldest * (1.0 - x) + self.middle * x;
        let to = self.middle * (1.0 - x) + self.newest * x;
        (self.middle + from * (1.0 - x) + to * x) * 0.5
    }
    fn quadratic(&self, x: f64) -> f64 {
        self.middle
            + self.oldest * (1.0 - x) * (1.0 - x)
            + self.middle * 2.0 * (1.0 - x) * x
            + self.newest * x * x
    }
}

#[derive(Debug)]
struct Window {
    phase: f64,
    sums: [f64; 2],
    history: [History; 2],
}
impl Default for Window {
    fn default() -> Self {
        Self {
            phase: 1.0,
            sums: [0.0; 2],
            history: Default::default(),
        }
    }
}
impl Window {
    fn advance<const N: usize>(
        &mut self,
        frame: [f64; N],
        step: f64,
        gate: f64,
        peak: Option<&mut f64>,
    ) {
        self.phase += step;
        for (sum, sample) in self.sums.iter_mut().zip(frame) {
            *sum += sample.abs() * step;
        }
        if self.phase > 1.0 {
            self.phase -= 1.0;
            // Only the fast window tracks the linked maximum between updates.
            if let Some(maximum) = peak {
                if *maximum < gate {
                    self.sums.fill(*maximum / gate);
                }
                *maximum = 0.0;
            }
            for (history, sum) in self.history.iter_mut().zip(self.sums) {
                history.push(if sum < gate { 0.0 } else { sum });
            }
            self.sums.fill(0.0);
        }
    }
    fn level(&self, i: usize) -> f64 {
        self.history[i].blend(self.phase)
    }
}

#[derive(Debug)]
pub struct Dynamics2 {
    fast: Window,
    slow: Window,
    gate: f64,
    maximum: f64,
}
impl Default for Dynamics2 {
    fn default() -> Self {
        Self {
            fast: Window::default(),
            slow: Window::default(),
            gate: 2.0,
            maximum: 0.0,
        }
    }
}

#[derive(Debug)]
pub struct GateSettings {
    scale: f64,
    threshold: f64,
    fast: f64,
    slow: f64,
    gate: f64,
}
impl Dynamics2 {
    fn gate_gain(&mut self, level: f64, s: &GateSettings) -> f64 {
        if level > s.gate + s.slow * self.gate {
            self.gate = (self.gate * s.scale * 3.0 + 3.0) * (0.25 / s.scale);
        } else {
            self.gate = (self.gate - s.slow * s.slow).max(0.0);
        }
        if self.gate < 1.0 && s.gate > 0.0 {
            self.gate
        } else {
            1.0
        }
    }
    fn gain(&self, i: usize, threshold: f64) -> f64 {
        let fast = self.fast.level(i);
        let slow = self.slow.level(i);
        let maximum = slow.max(fast);
        let scale = if maximum > 0.0 {
            1.0 / maximum
        } else {
            maximum
        };
        let fade = (slow * -scale + fast * scale + 1.0) * 0.5;
        1.0 - ((slow * (1.0 - fade) + fast * fade) * threshold).min(1.0)
    }
}

impl Dynamics<4> for Dynamics2 {
    type Settings = GateSettings;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[threshold, attack, release, gate]: &[f32; 4],
    ) -> GateSettings {
        let scale = math::scale(rate);
        let threshold = (1.0 - f64::from(threshold)).powf(6.0) * 8.0;
        let fast = (1.0 - f64::from(attack)).powf(8.0) / scale;
        let slow = ((1.0 - f64::from(release)).powf(12.0) / scale - fast * 0.5).clamp(1e-5, 1.0);
        let gate = f64::from(gate).powf(4.0).powf((threshold + 1.0).sqrt());
        GateSettings {
            scale,
            threshold,
            fast: fast.clamp(0.0001, 1.0),
            slow,
            gate,
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &GateSettings) -> [f64; N] {
        let gate = self.gate_gain(peak(dry), s);
        let driven = dry.map(|x| x * (s.threshold * 0.5 + 1.0));
        self.maximum = self.maximum.max(peak(driven));
        self.fast
            .advance(driven, s.fast, s.gate, Some(&mut self.maximum));
        self.slow.advance(driven, s.slow, s.gate, None);
        std::array::from_fn(|i| driven[i] * self.gain(i, s.threshold) * gate)
    }
}

const GOLDEN: f64 = 0.6180339887498949;
const PHI: f64 = 1.618033988749895;

#[derive(Debug)]
struct Timing {
    step: f64,
    trim: f64,
    release: f64,
    threshold: f64,
    limit: f64,
}
impl Timing {
    fn new(rate: f64, threshold: f32, attack: f32, release: f32) -> Self {
        let scale = math::scale(rate);
        let interval = 2.0 / scale.powf(0.5 - (scale - 1.0) * 0.0375);
        let rate = |v: f32, floor: f64| {
            (((1.0 - f64::from(v)) * 0.4).powf(4.0) / scale).max(floor) / interval
        };
        let steps = (1.0 / rate(attack, 0.0001)).trunc();
        let step = 0.99999999 / steps;
        let threshold = (f64::from(threshold) + GOLDEN).powf(2.0) * PHI;
        Self {
            step,
            trim: 1.0 - step * (steps / (steps + 1.0)),
            release: rate(release, 1e-5),
            threshold,
            limit: threshold.sqrt(),
        }
    }
}

#[derive(Debug)]
struct Detector {
    history: History,
    phase: f64,
    minimum: f64,
    total: f64,
    gain: f64,
}
// The first sample is scaled by the preceding gain.
impl Default for Detector {
    fn default() -> Self {
        Self {
            history: History::default(),
            phase: 0.0,
            minimum: 0.0,
            total: 0.0,
            gain: 1.0,
        }
    }
}

impl Detector {
    fn track(&mut self, level: f64, s: &Timing) -> f64 {
        let target = level.min(s.limit * self.gain * GOLDEN);
        self.minimum = (self.minimum - s.release).max(target);
        self.total += self.minimum * s.step;
        self.phase += s.step;
        if self.phase > s.trim {
            self.phase = 0.0;
            self.history.push(std::mem::take(&mut self.total));
        }
        self.gain = 1.0 - self.history.quadratic(self.phase).min(0.9999);
        self.gain
    }
}

#[derive(Debug, Default)]
pub struct Dynamics3(Detector);
#[derive(Debug)]
pub struct Blend {
    timing: Timing,
    dry: f64,
    compress: bool,
}
impl Dynamics<4> for Dynamics3 {
    type Settings = Blend;
    const DECORRELATE: bool = true;
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[threshold, attack, release, wet]: &[f32; 4],
    ) -> Blend {
        let timing = Timing::new(rate, threshold, attack, release);
        let dry = (1.0 - (f64::from(wet) - 0.5).abs() * 2.0).powf(PHI);
        Blend {
            timing,
            dry,
            compress: f64::from(wet) > 0.499999,
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Blend) -> [f64; N] {
        let threshold = s.timing.threshold;
        if threshold > 4.236 {
            if self.0.phase != 0.0
                || self.0.history.newest != 0.0
                || self.0.history.middle != 0.0
                || self.0.history.oldest != 0.0
            {
                self.0.track(0.0, &s.timing);
            }
            return dry;
        }
        let driven = dry.map(|x| {
            if s.compress {
                x * (self.0.gain / threshold)
            } else {
                x / threshold
            }
        });
        // A signed level lets negative input lower the detector without bound.
        let gain = self.0.track(peak(driven), &s.timing);
        let wet = 1.0 - s.dry;
        std::array::from_fn(|i| {
            let x = if s.compress {
                driven[i] * wet * gain * threshold
            } else {
                driven[i] / (0.1 + threshold) * wet / gain
            };
            clip::soft_saturate(x) + dry[i] * s.dry * (1.0 - gain * wet)
        })
    }
}

#[derive(Debug, Default)]
pub struct Dynamics4 {
    detector: Detector,
    shapers: [clip::Compensation; 2],
    peak: f64,
}
#[derive(Debug)]
pub struct Drive {
    timing: Timing,
    ratio: f64,
    drive: f64,
    output: f64,
}
impl Dynamics<4> for Dynamics4 {
    type Settings = Drive;
    const DECORRELATE: bool = true;
    fn begin_block<const N: usize>(&mut self, channels: [&[f64]; N]) {
        self.peak = channels
            .into_iter()
            .flatten()
            .map(|x| x.abs())
            .fold(0.0, f64::max);
    }
    fn prepare<const N: usize>(
        &mut self,
        rate: f64,
        &[drive, amount, attack, release]: &[f32; 4],
    ) -> Drive {
        let timing = Timing::new(rate, amount, attack, release);
        let ratio = (1.0 - f64::from(amount)).powf(PHI);
        let drive = f64::from(drive) * 10.0;
        Drive {
            timing,
            ratio,
            drive,
            output: if drive == 0.0 {
                1.0
            } else {
                1.0 / drive.sqrt()
            },
        }
    }
    fn process<const N: usize>(&mut self, dry: [f64; N], s: &Drive) -> [f64; N] {
        let threshold = s.timing.threshold;
        let previous = self.detector.gain / threshold;
        let gain = self.detector.track(self.peak * s.drive, &s.timing);
        std::array::from_fn(|i| {
            let x = dry[i] * s.drive;
            let wet = x * previous * (1.0 - s.ratio) * gain * threshold;
            let mixed = wet + x * s.ratio * (1.0 - gain * (1.0 - s.ratio));
            let driven = mixed * s.drive;
            self.shapers[i].apply(driven, clip::soft_saturate(driven)) * s.output
        })
    }
}
