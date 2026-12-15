//! ConsoleH and ConsoleX2 decode, compress and finish their mixes alike.
//! ConsoleH interleaves filter sections, just as ConsoleX does.
use super::{
    strip::LinearControl,
    x2::{Averages, Envelope, Pan},
};
use crate::{
    filters::{Coefficients, Highpass, Lowpass, Response, limits::THREE, sections::RampedSection},
    ramp,
};

#[derive(Debug, Default)]
struct Cut {
    stages: [RampedSection; 3],
    engaged: bool,
    retune: super::strip::Retune,
}

impl Cut {
    fn tune<R: Response>(&mut self, frequency: f64, engaged: bool, first: bool) {
        self.engaged = engaged;
        let gain = self.retune.gain(frequency);
        for (stage, q) in self.stages.iter_mut().zip(THREE) {
            if gain < 1.0 {
                stage.scale_history(gain);
            }
            let target = Coefficients::tune::<R>(frequency, q);
            stage.coefficients.retune(target);
            if first {
                stage.coefficients.start = target;
            }
        }
    }

    fn process<const LIMIT: u16>(
        &mut self,
        index: usize,
        input: [f64; 2],
        ramp: ramp::Ramp,
    ) -> [f64; 2] {
        if index == 0 {
            self.retune.advance();
        }
        let stage = &mut self.stages[index];
        if !self.engaged {
            // The ramp keeps following the control even when the signal bypasses this cut.
            stage.clear();
            return input;
        }
        let filtered = stage.filter(input, ramp);
        stage.bound::<LIMIT>();
        filtered
    }
}

#[derive(Debug, Default)]
pub struct Cuts {
    highpass: Cut,
    lowpass: Cut,
}

impl Cuts {
    fn tune(&mut self, highpass: f64, lowpass: f64, lowpass_enabled: bool, rate: f64) {
        let cutoff = |x: f64| ((x.powf(3.0) * 24000.0 + 10.0) / rate).min(0.495);
        let first = self.highpass.stages[0].coefficients.end.feedforward[0] == 0.0;
        self.highpass
            .tune::<Highpass>(cutoff(highpass), highpass != 0.0, first);
        self.lowpass
            .tune::<Lowpass>(cutoff(lowpass), lowpass_enabled, first);
    }

    pub fn tune_h(&mut self, highpass: f64, lowpass: f64, rate: f64) {
        self.tune(highpass, lowpass, lowpass != 1.0, rate);
    }

    pub fn tune_x(&mut self, highpass: f32, lowpass: f32, rate: f64) {
        self.tune(
            f64::from(highpass),
            1.0 - f64::from(lowpass),
            lowpass != 0.0,
            rate,
        );
    }

    // ConsoleH allows both EQ boosts into its final pair before saturation.
    #[inline]
    pub fn process_h(&mut self, stage: usize, frame: [f64; 2], ramp: ramp::Ramp) -> [f64; 2] {
        let frame = self.highpass.process::<{ u16::MAX }>(stage, frame, ramp);
        self.lowpass.process::<{ u16::MAX }>(stage, frame, ramp)
    }

    #[inline]
    pub fn process_x(&mut self, stage: usize, frame: [f64; 2], ramp: ramp::Ramp) -> [f64; 2] {
        let frame = self.highpass.process::<16>(stage, frame, ramp);
        self.lowpass.process::<16>(stage, frame, ramp)
    }
}

#[inline]
pub fn decode(x: f64) -> f64 {
    if x.abs() > 1.0 {
        x.signum()
    } else if x > 0.0 {
        -((-x).ln_1p() * 0.6180339887498949).exp_m1()
    } else if x < 0.0 {
        (x.ln_1p() * 0.6180339887498949).exp_m1()
    } else {
        x
    }
}

#[derive(Debug, Default)]
pub struct Compressor {
    fast: Envelope,
    slow: Envelope,
    threshold: f64,
    fast_step: f64,
    slow_step: f64,
}

impl Compressor {
    pub fn prepare(&mut self, threshold: f64, scale: f64) {
        let amount = 1.0 - threshold;
        self.threshold = amount.powf(6.0) * 8.0;
        self.fast_step = (amount.powf(12.360679774997898) / scale).clamp(1e-05, 1.0);
        self.slow_step = (amount.powf(10.0) / scale).clamp(1e-05, 1.0);
    }

    #[inline]
    pub fn process(&mut self, frame: [f64; 2]) -> [f64; 2] {
        if self.threshold == 0.0 {
            self.fast.clear_sum();
            self.slow.clear_sum();
            return frame;
        }
        let driven = frame.map(|x| x * (self.threshold * 0.5 + 1.0));
        let peak = driven[0].abs().max(driven[1].abs());
        let fast = self.fast.sample(peak, self.fast_step, 1.0);
        let slow = self.slow.sample(peak, self.slow_step, 1.0);
        let gain = compression_gain(fast, slow, self.threshold);
        driven.map(|x| x * gain)
    }
}

fn compression_gain(fast: f64, slow: f64, threshold: f64) -> f64 {
    let maximum = slow.max(fast);
    let scale = if maximum > 0.0 {
        1.0 / maximum
    } else {
        maximum
    };
    let fade = (slow * -scale + fast * scale + 1.0) * 0.5;
    1.0 - ((slow * (1.0 - fade) + fast * fade) * threshold).min(1.0)
}

#[derive(Debug)]
struct Window {
    phase: f64,
    sum: [f64; 2],
    points: [[f64; 2]; 3],
}

impl Default for Window {
    fn default() -> Self {
        Self {
            phase: 1.0,
            sum: [0.0; 2],
            points: [[0.0; 2]; 3],
        }
    }
}

impl Window {
    fn levels(&mut self, frame: [f64; 2], clock: super::Timing) -> [f64; 2] {
        for (sum, sample) in self.sum.iter_mut().zip(frame) {
            *sum += sample.abs() * clock.step;
        }
        if clock.tick(&mut self.phase) {
            self.points = [
                std::mem::take(&mut self.sum),
                self.points[0],
                self.points[1],
            ];
        }
        let t = self.phase;
        let [newest, middle, oldest] = self.points;
        std::array::from_fn(|i| {
            (middle[i]
                + oldest[i] * (1.0 - t) * (1.0 - t)
                + middle[i] * 2.0 * (1.0 - t) * t
                + newest[i] * t * t)
                * 0.5
        })
    }
}

/// Standalone X2Buss tracks both channels independently. Its windows
/// snap to whole sample counts and keep ticking when compression is off.
#[derive(Debug, Default)]
pub struct IndependentCompressor {
    fast: Window,
    slow: Window,
}

#[derive(Debug)]
pub struct Windows {
    fast: super::Timing,
    slow: super::Timing,
    threshold: f64,
}

impl Windows {
    pub fn new(threshold: f64, scale: f64) -> Self {
        let amount = 1.0 - threshold;
        let timing = |power| super::Timing::new((amount.powf(power) / scale).clamp(1e-05, 1.0));
        Self {
            fast: timing(12.360679774997898),
            slow: timing(10.0),
            threshold: amount.powf(6.0) * 8.0,
        }
    }
}

impl IndependentCompressor {
    #[inline]
    pub fn process(&mut self, frame: [f64; 2], settings: &Windows) -> [f64; 2] {
        let driven = frame.map(|x| x * (settings.threshold * 0.5 + 1.0));
        let fast = self.fast.levels(driven, settings.fast);
        let slow = self.slow.levels(driven, settings.slow);
        if settings.threshold == 0.0 {
            return frame;
        }
        std::array::from_fn(|i| driven[i] * compression_gain(fast[i], slow[i], settings.threshold))
    }
}

#[derive(Debug, Default)]
struct Slew {
    previous: f64,
    slew: f64,
    averages: Averages,
}

impl Slew {
    fn darken(&mut self, input: f64, position: usize, spacing: usize, weight: f64) -> f64 {
        let dark = self.averages.process(input, position, spacing);
        self.slew += (self.previous - input).abs();
        self.previous = input;
        let blend = (self.slew * self.slew * weight).min(1.0);
        self.slew = (self.slew * 0.78).max(2.3999632297286535);
        input * (1.0 - blend) + dark * blend
    }
}

fn saturate(input: f64) -> f64 {
    let mut sample = input.clamp(-2.032610446872596, 2.032610446872596);
    let square = sample * sample;
    let mut power = sample * square;
    sample -= power * 0.125;
    power *= square;
    sample += power * 0.0078125;
    power *= square;
    sample -= power * 0.000244140625;
    power *= square;
    sample += power * 3.814697265625e-06;
    power *= square;
    sample - power * 2.9802322387695312e-08
}

#[derive(Debug)]
pub struct Output {
    pan: Pan,
    fader: LinearControl,
    channels: [Slew; 2],
    position: usize,
    spacing: usize,
    weight: f64,
}

impl Default for Output {
    fn default() -> Self {
        Self {
            pan: Pan::default(),
            fader: LinearControl::new(0.5),
            channels: Default::default(),
            position: 0,
            spacing: 2,
            weight: 0.0,
        }
    }
}

impl Output {
    pub fn prepare(&mut self, pan: f64, fader: f64, scale: f64) {
        self.pan.set(pan);
        self.fader.set(fader * 2.0);
        self.spacing = ((scale * 2.0).floor() as usize).clamp(2, 32);
        self.weight = 0.0635 - scale * 0.0018436;
    }

    #[inline]
    pub fn process(&mut self, frame: [f64; 2], ramp: ramp::Ramp) -> [f64; 2] {
        let frame = self.pan.apply(frame, self.fader.gain(ramp) * 2.0, ramp);
        let position = self.position;
        self.position = (position + 1) % 32;
        std::array::from_fn(|ch| {
            saturate(self.channels[ch].darken(frame[ch], position, self.spacing, self.weight))
        })
    }
}
