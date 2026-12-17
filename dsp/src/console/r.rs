//! ConsoleR channel and bus processing. All channels share the block peak,
//! compressor envelope and control clock but keep separate filter histories.
use super::strip::{Correction, RetroBass, Transfer, interpolate};
use super::{
    Timing,
    compressor::{self, Detector, Response},
};
use crate::mid_bump::{self, Equalizer, Tuning};

/// Control points for one quadratic smoothing cycle and its current output.
#[derive(Debug, Clone, Copy)]
struct ControlHistory {
    target: f64,
    previous: f64,
    oldest: f64,
    output: f64,
}

impl ControlHistory {
    fn new(initial: f64) -> Self {
        Self {
            target: initial,
            previous: initial,
            oldest: initial,
            output: initial,
        }
    }

    // ConsoleR holds a value that has reached its target, including on a reversal.
    fn follow(&mut self, target: f64, phase: f64) -> f64 {
        if phase == 0.0 {
            self.oldest = self.previous;
            self.previous = self.target;
            self.target = target;
        }
        if self.output != self.target {
            self.output = interpolate(self.oldest, self.previous, self.target, phase);
        }
        self.output
    }
}

#[derive(Debug)]
pub struct Block<const N: usize> {
    mode: f64,
    peak: f64,
    smoothing: Timing,
    compression: Response,
    highpass: f64,
    drive: f64,
    threshold: f64,
    ratio: f64,
    eq: mid_bump::Settings,
    levels: [f64; 3],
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
        // Smooth only the numerator of sqrt(level^3 / frequency / q).
        // Interpolating the endpoint gains overdrives intermediate tunings.
        let levels = [eq[0], eq[3], eq[6]].map(|x| x * x.sqrt());
        let eq = mid_bump::tune(scale, eq);
        Self {
            mode,
            peak,
            smoothing: Timing::smoothing(scale, smooth),
            compression: Response::new(scale, attack, release),
            highpass: (highpass * 0.5).powf(2.0) / scale,
            drive: drive * 10.0,
            threshold: compressor::threshold(comp),
            ratio: compressor::ratio(comp),
            eq,
            levels,
            gain,
        }
    }
}

#[derive(Debug)]
struct Band {
    frequency: ControlHistory,
    q: ControlHistory,
    level: ControlHistory,
    moving: bool,
}

impl Band {
    fn new(tuning: &Tuning, level: f64) -> Self {
        Self {
            frequency: ControlHistory::new(tuning.frequency),
            q: ControlHistory::new(tuning.q),
            level: ControlHistory::new(level),
            moving: false,
        }
    }

    fn next(&mut self, target: &Tuning, level: f64, phase: f64, oversample: bool) -> Tuning {
        let frequency = self.frequency.follow(target.frequency, phase);
        let q = self.q.follow(target.q, phase);
        let amount = self.level.follow(level, phase);
        self.moving =
            frequency != self.frequency.target || q != self.q.target || amount != self.level.target;
        let gain = if phase == 0. && !self.moving {
            target.gain
        } else {
            // The treble integrator takes two half steps at lower rates.
            let step = if oversample {
                2. * frequency
            } else {
                frequency
            };
            amount / (step * q).sqrt()
        };
        Tuning { gain, frequency, q }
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
    eq: mid_bump::Settings,
    gain: [ControlHistory; N],
}

impl<const N: usize> Smoother<N> {
    fn update_eq(&mut self, block: &Block<N>, channels: &mut [Channel; N], tick: bool) {
        self.eq.oversample = block.eq.oversample;
        for (i, band) in self.bands.iter_mut().enumerate() {
            // Between clock ticks a settled band keeps its exact gain.
            if !tick && !band.moving {
                continue;
            }
            let next = band.next(
                &block.eq.bands[i],
                block.levels[i],
                self.phase,
                i == 0 && self.eq.oversample,
            );
            let old = &mut self.eq.bands[i];
            next.retune(old, i, channels.each_mut().map(|ch| &mut ch.eq));
            *old = next;
        }
    }
    fn new(initial: &Block<N>) -> Self {
        Self {
            phase: 0.0,
            highpass: ControlHistory::new(initial.highpass),
            drive: ControlHistory::new(initial.drive),
            threshold: ControlHistory::new(initial.threshold),
            ratio: ControlHistory::new(initial.ratio),
            bands: std::array::from_fn(|i| Band::new(&initial.eq.bands[i], initial.levels[i])),
            eq: initial.eq.clone(),
            gain: initial.gain.map(ControlHistory::new),
        }
    }
}

#[derive(Debug)]
pub struct Processor<const N: usize> {
    channels: [Channel; N],
    compressor: Detector,
    smoother: Option<Smoother<N>>,
}

impl<const N: usize> Default for Processor<N> {
    fn default() -> Self {
        Self {
            channels: std::array::from_fn(|_| Channel::default()),
            compressor: Detector::default(),
            smoother: None,
        }
    }
}

impl<const N: usize> Processor<N> {
    pub fn process(&mut self, frame: [f64; N], block: &Block<N>) -> [f64; N] {
        let controls = self.smoother.get_or_insert_with(|| Smoother::new(block));
        let tick = block.smoothing.tick(&mut controls.phase);
        let phase = controls.phase;
        let highpass = controls.highpass.follow(block.highpass, phase);
        let drive = controls.drive.follow(block.drive, phase);
        let threshold = controls.threshold.follow(block.threshold, phase);
        let ratio = controls.ratio.follow(block.ratio, phase);
        controls.update_eq(block, &mut self.channels, tick);
        let bus = block.mode > 0.5;

        let filtered: [f64; N] = std::array::from_fn(|i| {
            let ch = &mut self.channels[i];
            let x = if bus {
                ch.transfer
                    .decode(frame[i], block.mode, Correction::Limited)
            } else {
                frame[i]
            };
            ch.bass.process(x, highpass)
        });
        let compressed = self.compressor.process_block_peak(
            filtered,
            &block.compression,
            block.peak,
            drive,
            threshold,
            ratio,
        );
        std::array::from_fn(|i| {
            let ch = &mut self.channels[i];
            let saturated = ch.transfer.drive(compressed[i] * drive);
            let equalized = ch.eq.process(saturated, &controls.eq);
            let output = equalized * controls.gain[i].follow(block.gain[i], phase);
            if bus {
                output
            } else {
                ch.transfer.encode(output, block.mode, Correction::Limited)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn returning_to_the_held_value_keeps_the_output_still() {
        let mut control = super::ControlHistory::new(0.5);
        assert_eq!(control.follow(1.0, 0.0), 0.5);
        assert_eq!(control.follow(0.5, 0.0), 0.5);
        assert_eq!(control.follow(0.5, 0.5), 0.5);
    }
}
