//! ConsoleR channel and bus processing. All channels share the block peak,
//! compressor envelope and control clock but keep separate filter histories.
use super::Timing;
use super::strip::{self, RetroBass, Transfer};
use crate::mid_bump::{Equalizer, Tuning};

pub(crate) struct Block<const N: usize> {
    mode: f64,
    peak: f64,
    oversample: bool,
    smoothing: Timing,
    attack: Timing,
    release: f64,
    highpass: f64,
    drive: f64,
    threshold: f64,
    ratio: f64,
    eq: [Tuning; 3],
    gain: [f64; N],
}

impl<const N: usize> Block<N> {
    pub(crate) fn new(rate: f64, params: &[f32; 16], gain: [f64; N], peak: f64) -> Self {
        let [
            mode,
            smooth,
            highpass,
            drive,
            comp,
            attack,
            release,
            eq @ ..,
        ] = params.map(f64::from);
        let scale = (1.0 / 48000.0) * rate;
        let (eq, oversample) = crate::mid_bump::tune(scale, eq);
        let (attack, release) = Timing::compressor(scale, attack, release);
        Self {
            mode,
            peak,
            oversample,
            smoothing: Timing::smoothing(scale, smooth),
            attack,
            release,
            highpass: (highpass * 0.5).powf(2.0) / scale,
            drive: drive * 10.0,
            threshold: (comp + 0.6180339887498949).powf(2.0) * 1.618033988749895,
            ratio: (1.0 - comp).powf(1.618033988749895),
            eq,
            gain,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Control([f64; 4]);

impl Control {
    fn next(&mut self, target: f64, phase: f64) -> f64 {
        if phase == 0.0 {
            strip::latch(&mut self.0);
            self.0[0] = target;
        }
        strip::interpolate(&mut self.0, phase, true);
        self.0[3]
    }
}

#[derive(Debug)]
struct Band {
    frequency: Control,
    q: Control,
    gain: Control,
}

impl Band {
    fn new(frequency: f64) -> Self {
        Self {
            frequency: Control([frequency; 4]),
            q: Control([0.25; 4]),
            gain: Control::default(),
        }
    }

    fn next(&mut self, target: &Tuning, phase: f64) -> Tuning {
        Tuning {
            frequency: self.frequency.next(target.frequency, phase),
            q: self.q.next(target.q, phase),
            gain: self.gain.next(target.gain, phase),
        }
    }
}

#[derive(Debug, Default)]
struct Compressor {
    threshold: Control,
    ratio: Control,
    envelope: f64,
    peak: f64,
    sum: f64,
    history: [f64; 3],
    phase: f64,
}

impl Compressor {
    fn follow<const N: usize>(&mut self, block: &Block<N>, drive: f64, threshold: f64) {
        let limit = threshold.sqrt() * self.envelope * 0.6180339887498949;
        self.peak = (self.peak - block.release).max((block.peak * drive).min(limit));
        self.sum += self.peak * block.attack.step;
        if block.attack.tick(&mut self.phase) {
            self.history = [self.sum, self.history[0], self.history[1]];
            self.sum = 0.0;
        }
        let [newest, mid, oldest] = self.history;
        let t = self.phase;
        let reduction =
            mid + oldest * (1.0 - t) * (1.0 - t) + mid * 2.0 * (1.0 - t) * t + newest * t * t;
        self.envelope = 1.0 - reduction.min(0.9999);
    }

    fn process<const N: usize>(
        &mut self,
        frame: [f64; N],
        block: &Block<N>,
        phase: f64,
        drive: f64,
    ) -> [f64; N] {
        let threshold = self.threshold.next(block.threshold, phase);
        let ratio = self.ratio.next(block.ratio, phase);
        // The input sees the previous envelope. Both mix terms use the new one.
        let input_gain = self.envelope / threshold;
        self.follow(block, drive, threshold);
        frame.map(|x| {
            let dry = x * drive;
            let wet = dry * input_gain * (1.0 - ratio) * self.envelope * threshold;
            wet + dry * ratio * (1.0 - self.envelope * (1.0 - ratio))
        })
    }
}

#[derive(Debug, Default)]
struct Channel {
    transfer: Transfer,
    bass: RetroBass,
    eq: Equalizer,
    gain: Control,
}

#[derive(Debug)]
pub(crate) struct Processor<const N: usize> {
    channels: [Channel; N],
    phase: f64,
    highpass: Control,
    drive: Control,
    compressor: Compressor,
    bands: [Band; 3],
}

impl<const N: usize> Default for Processor<N> {
    fn default() -> Self {
        Self {
            channels: std::array::from_fn(|_| Channel::default()),
            phase: 0.0,
            highpass: Control::default(),
            drive: Control::default(),
            compressor: Compressor {
                threshold: Control([2.0; 4]),
                ..Compressor::default()
            },
            bands: [0.75, 0.025, 5e-5].map(Band::new),
        }
    }
}

impl<const N: usize> Processor<N> {
    pub(crate) fn process(&mut self, frame: [f64; N], block: &Block<N>) -> [f64; N] {
        block.smoothing.tick(&mut self.phase);
        let highpass = self.highpass.next(block.highpass, self.phase);
        let drive = self.drive.next(block.drive, self.phase);
        let tuning = std::array::from_fn(|i| self.bands[i].next(&block.eq[i], self.phase));
        let bus = block.mode > 0.5;

        let filtered = std::array::from_fn(|i| {
            let ch = &mut self.channels[i];
            let x = if bus {
                ch.transfer.decode(frame[i], block.mode, true)
            } else {
                frame[i]
            };
            ch.bass.process(x, highpass)
        });
        let compressed = self.compressor.process(filtered, block, self.phase, drive);
        std::array::from_fn(|i| {
            let ch = &mut self.channels[i];
            let saturated = ch.transfer.drive(compressed[i] * drive);
            let equalized = ch.eq.process(saturated, &tuning, block.oversample);
            let output = equalized * ch.gain.next(block.gain[i], self.phase);
            if bus {
                output
            } else {
                ch.transfer.encode(output, block.mode, true)
            }
        })
    }
}
