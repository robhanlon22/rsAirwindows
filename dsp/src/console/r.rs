//! ConsoleR channel and bus processing. Both layouts share the control
//! clock and EQ tuning. The mono pair keeps independent peak detectors.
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

    fn set(&mut self, target: f64) {
        self.oldest = self.previous;
        self.previous = self.target;
        self.target = target;
    }

    // Hold a value that has reached its target, including on a reversal.
    fn follow(&mut self, phase: f64) -> f64 {
        if self.output != self.target {
            self.output = interpolate(self.oldest, self.previous, self.target, phase);
        }
        self.output
    }
}

#[derive(Debug)]
pub struct Block<'a, const N: usize> {
    controls: &'a [f32; 16],
    scale: f64,
    gain: [f64; N],
    mode: f64,
    smoothing: Timing,
    compression: Response,
}

struct Targets {
    highpass: f64,
    drive: f64,
    threshold: f64,
    ratio: f64,
    eq: mid_bump::Settings,
    levels: [f64; 3],
}

impl<'a, const N: usize> Block<'a, N> {
    pub fn new(rate: f64, controls: &'a [f32; 16], gain: [f64; N]) -> Self {
        let scale = (1.0 / 48000.0) * rate;
        Self {
            controls,
            scale,
            gain,
            mode: f64::from(controls[0]),
            smoothing: Timing::smoothing(scale, f64::from(controls[1])),
            compression: Response::new(rate, scale, f64::from(controls[5]), f64::from(controls[6])),
        }
    }

    // This clock observes controls on its first frame and at cycle
    // boundaries. Mode, attack, release and clock rate remain live.
    fn targets(&self) -> Targets {
        let [_, _, highpass, drive, comp, _, _, eq @ ..] = self.controls.map(f64::from);
        let scale = self.scale;
        // Smooth only the numerator of sqrt(level^3 / frequency / q).
        // Interpolating the endpoint gains overdrives intermediate tunings.
        let levels = [eq[0], eq[3], eq[6]].map(|x| x * x.sqrt());
        let eq = mid_bump::tune(scale, eq);
        Targets {
            highpass: (highpass * 0.5).powf(2.0) / scale,
            drive: drive * 10.0,
            threshold: compressor::threshold(comp),
            ratio: compressor::ratio(comp),
            eq,
            levels,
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

    fn next(&mut self, target: Option<(&Tuning, f64)>, phase: f64, oversample: bool) -> Tuning {
        if let Some((tuning, level)) = target {
            self.frequency.set(tuning.frequency);
            self.q.set(tuning.q);
            self.level.set(level);
        }
        let frequency = self.frequency.follow(phase);
        let q = self.q.follow(phase);
        let amount = self.level.follow(phase);
        self.moving =
            frequency != self.frequency.target || q != self.q.target || amount != self.level.target;
        let gain = if let Some((tuning, _)) = target
            && !self.moving
        {
            tuning.gain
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
    fn advance(&mut self, block: &Block<'_, N>, channels: &mut [Channel; N]) {
        self.eq.oversample = block.scale < 1.2;
        let target = block
            .smoothing
            .tick(&mut self.phase)
            .then(|| block.targets());
        if let Some(t) = &target {
            self.highpass.set(t.highpass);
            self.drive.set(t.drive);
            self.threshold.set(t.threshold);
            self.ratio.set(t.ratio);
            for (lane, value) in self.gain.iter_mut().zip(block.gain) {
                lane.set(value);
            }
        }
        for (i, band) in self.bands.iter_mut().enumerate() {
            // Between clock ticks a settled band keeps its exact gain.
            if target.is_none() && !band.moving {
                continue;
            }
            let next = band.next(
                target.as_ref().map(|t| (&t.eq.bands[i], t.levels[i])),
                self.phase,
                i == 0 && self.eq.oversample,
            );
            let old = &mut self.eq.bands[i];
            next.retune(old, i, channels.each_mut().map(|ch| &mut ch.eq));
            *old = next;
        }
    }
    fn new(block: &Block<'_, N>) -> Self {
        let initial = block.targets();
        Self {
            phase: 0.0,
            highpass: ControlHistory::new(initial.highpass),
            drive: ControlHistory::new(initial.drive),
            threshold: ControlHistory::new(initial.threshold),
            ratio: ControlHistory::new(initial.ratio),
            bands: std::array::from_fn(|i| Band::new(&initial.eq.bands[i], initial.levels[i])),
            eq: initial.eq,
            gain: block.gain.map(ControlHistory::new),
        }
    }
}

#[derive(Debug)]
pub struct Processor<const N: usize, const D: usize = 1> {
    channels: [Channel; N],
    compressor: [Detector; D],
    smoother: Option<Smoother<N>>,
}

impl<const N: usize, const D: usize> Default for Processor<N, D> {
    fn default() -> Self {
        Self {
            channels: std::array::from_fn(|_| Channel::default()),
            compressor: std::array::from_fn(|_| Detector::default()),
            smoother: None,
        }
    }
}

impl<const N: usize, const D: usize> Processor<N, D> {
    pub fn process(&mut self, frame: [f64; N], block: &Block<'_, N>) -> [f64; N] {
        let controls = self.smoother.get_or_insert_with(|| Smoother::new(block));
        controls.advance(block, &mut self.channels);
        let phase = controls.phase;
        let highpass = controls.highpass.follow(phase);
        let drive = controls.drive.follow(phase);
        let threshold = controls.threshold.follow(phase);
        let ratio = controls.ratio.follow(phase);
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
        const { assert!(D == 1 || D == N) }
        let compressed = if D == 1 {
            self.compressor[0].process_block_peak(
                filtered,
                &block.compression,
                crate::math::peak(frame),
                drive,
                threshold,
                ratio,
            )
        } else {
            std::array::from_fn(|i| {
                self.compressor[i].process_block_peak(
                    [filtered[i]],
                    &block.compression,
                    crate::math::peak([frame[i]]),
                    drive,
                    threshold,
                    ratio,
                )[0]
            })
        };
        std::array::from_fn(|i| {
            let ch = &mut self.channels[i];
            let saturated = ch.transfer.drive(compressed[i] * drive);
            let equalized = ch.eq.process(saturated, &controls.eq);
            let output = equalized * controls.gain[i].follow(phase);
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
        control.set(1.0);
        assert_eq!(control.follow(0.0), 0.5);
        control.set(0.5);
        assert_eq!(control.follow(0.0), 0.5);
        assert_eq!(control.follow(0.5), 0.5);
    }
}
