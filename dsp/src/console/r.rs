//! ConsoleR channel and bus processing. All channels share the block peak,
//! compressor envelope and control clock but keep separate filter histories.
use super::Timing;
use super::strip::{ControlHistory, Correction, RetroBass, Transfer};
use crate::mid_bump::{self, Equalizer, Tuning};

#[derive(Debug)]
pub struct Block<const N: usize> {
    mode: f64,
    peak: f64,
    smoothing: Timing,
    attack: Timing,
    release: f64,
    highpass: f64,
    drive: f64,
    threshold: f64,
    ratio: f64,
    eq: mid_bump::Settings,
    gain: [f64; N],
}

impl<const N: usize> Block<N> {
    pub fn new(rate: f64, params: &[f32; 16], gain: [f64; N], peak: f64) -> Self {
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
        let eq = mid_bump::tune(scale, eq);
        let (attack, release) = Timing::compressor(scale, attack, release);
        Self {
            mode,
            peak,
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

#[derive(Debug)]
struct Band {
    frequency: ControlHistory,
    q: ControlHistory,
    gain: ControlHistory,
}

impl Band {
    fn new(tuning: &Tuning) -> Self {
        Self {
            frequency: ControlHistory::new(tuning.frequency),
            q: ControlHistory::new(tuning.q),
            gain: ControlHistory::new(tuning.gain),
        }
    }

    fn next(&mut self, target: &Tuning, phase: f64) -> Tuning {
        Tuning {
            frequency: self.frequency.follow(target.frequency, phase),
            q: self.q.follow(target.q, phase),
            gain: self.gain.follow(target.gain, phase),
        }
    }
}

#[derive(Debug)]
struct Compressor {
    envelope: f64,
    peak: f64,
    sum: f64,
    history: [f64; 3],
    phase: f64,
}

// The first frame sees the previous gain before the detector updates it.
impl Default for Compressor {
    fn default() -> Self {
        Self {
            envelope: 1.0,
            peak: 0.0,
            sum: 0.0,
            history: [0.0; 3],
            phase: 0.0,
        }
    }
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
        drive: f64,
        threshold: f64,
        ratio: f64,
    ) -> [f64; N] {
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
}

#[derive(Debug)]
struct Smoother<const N: usize> {
    phase: f64,
    highpass: ControlHistory,
    drive: ControlHistory,
    threshold: ControlHistory,
    ratio: ControlHistory,
    bands: [Band; 3],
    gain: [ControlHistory; N],
}

impl<const N: usize> Smoother<N> {
    fn new(initial: &Block<N>) -> Self {
        Self {
            phase: 0.0,
            highpass: ControlHistory::new(initial.highpass),
            drive: ControlHistory::new(initial.drive),
            threshold: ControlHistory::new(initial.threshold),
            ratio: ControlHistory::new(initial.ratio),
            bands: initial.eq.bands.each_ref().map(Band::new),
            gain: initial.gain.map(ControlHistory::new),
        }
    }
}

#[derive(Debug)]
pub struct Processor<const N: usize> {
    channels: [Channel; N],
    compressor: Compressor,
    smoother: Option<Smoother<N>>,
}

impl<const N: usize> Default for Processor<N> {
    fn default() -> Self {
        Self {
            channels: std::array::from_fn(|_| Channel::default()),
            compressor: Compressor::default(),
            smoother: None,
        }
    }
}

impl<const N: usize> Processor<N> {
    pub fn process(&mut self, frame: [f64; N], block: &Block<N>) -> [f64; N] {
        let controls = self.smoother.get_or_insert_with(|| Smoother::new(block));
        block.smoothing.tick(&mut controls.phase);
        let phase = controls.phase;
        let highpass = controls.highpass.follow(block.highpass, phase);
        let drive = controls.drive.follow(block.drive, phase);
        let threshold = controls.threshold.follow(block.threshold, phase);
        let ratio = controls.ratio.follow(block.ratio, phase);
        let tuning = mid_bump::Settings {
            bands: std::array::from_fn(|i| controls.bands[i].next(&block.eq.bands[i], phase)),
            ..block.eq
        };
        let bus = block.mode > 0.5;

        let filtered = std::array::from_fn(|i| {
            let ch = &mut self.channels[i];
            let x = if bus {
                ch.transfer
                    .decode(frame[i], block.mode, Correction::Limited)
            } else {
                frame[i]
            };
            ch.bass.process(x, highpass)
        });
        let compressed = self
            .compressor
            .process(filtered, block, drive, threshold, ratio);
        std::array::from_fn(|i| {
            let ch = &mut self.channels[i];
            let saturated = ch.transfer.drive(compressed[i] * drive);
            let equalized = ch.eq.process(saturated, &tuning);
            let output = equalized * controls.gain[i].follow(block.gain[i], phase);
            if bus {
                output
            } else {
                ch.transfer.encode(output, block.mode, Correction::Limited)
            }
        })
    }
}
