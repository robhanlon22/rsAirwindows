//! ConsoleH and ConsoleX2 decode, compress and finish their mixes alike.
//! ConsoleH interleaves filter sections, just as ConsoleX does.
use super::{
    purest,
    strip::{LinearControl, Pan},
    x2::Envelope,
};
use crate::{
    filters::{
        integrator::{Bank, Pass},
        limits::THREE,
    },
    ramp,
    tape::{AverageWindow, Averages},
};

#[derive(Debug, Default)]
struct Cut {
    bank: Bank<3>,
    engaged: bool,
    frequency: Option<f64>,
    rate: f64,
    fade: [ramp::Switch; 3],
}

/// Position of a filter section in the buss signal path.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Stage {
    Input,
    Middle,
    Output,
}

impl Cut {
    fn tune(&mut self, frequency: f64, engaged: bool, pass: Pass, rate: f64) {
        self.engaged = engaged;
        self.rate = rate;
        if engaged {
            self.frequency = Some(frequency);
        }
        self.bank
            .tune(self.frequency.unwrap_or(frequency), THREE, pass);
    }

    fn process<const LIMIT: u16>(
        &mut self,
        position: Stage,
        input: [f64; 2],
        ramp: ramp::Ramp,
    ) -> [f64; 2] {
        let index = position as usize;
        // The three cuts are distributed around the nonlinear stages.
        // Each section mixes its own dry input exactly once per sample.
        let mix = self.fade[index].advance(self.engaged, self.rate);
        if mix == 0. {
            self.bank.stages[index] = Default::default();
            return input;
        }
        let filtered = self.bank.filter(index, input, ramp);
        self.bank.stages[index].bound::<LIMIT>();
        crate::math::mix(input, filtered, mix)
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
        self.highpass
            .tune(cutoff(highpass), highpass != 0.0, Pass::High, rate);
        self.lowpass
            .tune(cutoff(lowpass), lowpass_enabled, Pass::Low, rate);
    }

    pub fn tune_h(&mut self, highpass: f64, lowpass: f64, rate: f64) {
        self.tune(highpass, lowpass, lowpass != 1.0, rate);
    }

    pub fn tune_x(&mut self, highpass: f32, lowpass: f32, rate: f64) {
        // The gates and fader can mute the later sections. A check at
        // the block boundary keeps them from retaining subnormal state.
        for cut in [&mut self.highpass, &mut self.lowpass] {
            if cut.engaged {
                for state in &mut cut.bank.stages {
                    state.settle();
                }
            }
        }
        self.tune(
            f64::from(highpass),
            1.0 - f64::from(lowpass),
            lowpass != 0.0,
            rate,
        );
    }

    // ConsoleH allows both EQ boosts into its final pair before saturation.
    #[inline]
    pub fn process_h(&mut self, stage: Stage, frame: [f64; 2], ramp: ramp::Ramp) -> [f64; 2] {
        let frame = self.highpass.process::<{ u16::MAX }>(stage, frame, ramp);
        self.lowpass.process::<{ u16::MAX }>(stage, frame, ramp)
    }

    #[inline]
    pub fn process_x(&mut self, stage: Stage, frame: [f64; 2], ramp: ramp::Ramp) -> [f64; 2] {
        let frame = self.highpass.process::<16>(stage, frame, ramp);
        self.lowpass.process::<16>(stage, frame, ramp)
    }
}

#[derive(Debug, Default)]
pub struct Compressor {
    fast: Envelope,
    slow: Envelope,
    idle: crate::stages::Idle,
    threshold: f64,
    fast_step: f64,
    slow_step: f64,
}

impl Compressor {
    pub fn prepare(&mut self, threshold: f64, scale: f64, frames: usize, quiet: bool) {
        let amount = 1.0 - threshold;
        self.threshold = amount.powf(6.0) * 8.0;
        // One control value covers the block. During a short bypass
        // discard the partial sums but keep the completed windows.
        let enabled = self.threshold > 0.;
        if self.idle.expired_on_resume(enabled, frames) || (!enabled && quiet) {
            self.fast = Envelope::default();
            self.slow = Envelope::default();
        } else if !enabled {
            self.fast.clear_sum();
            self.slow.clear_sum();
        }
        self.fast_step = (amount.powf(12.360679774997898) / scale).clamp(1e-05, 1.0);
        self.slow_step = (amount.powf(10.0) / scale).clamp(1e-05, 1.0);
    }

    #[inline]
    pub fn process(&mut self, frame: [f64; 2]) -> [f64; 2] {
        if self.threshold == 0.0 {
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
    fn darken(&mut self, input: f64, window: AverageWindow, weight: f64) -> f64 {
        let dark = self.averages.process(input, window);
        self.slew += (self.previous - input).abs();
        self.previous = input;
        let blend = (self.slew * self.slew * weight).min(1.0);
        self.slew = (self.slew * 0.78).max(2.3999632297286535);
        input * (1.0 - blend) + dark * blend
    }
}

#[derive(Debug)]
pub struct Output {
    pan: Pan,
    fader: LinearControl,
    channels: [Slew; 2],
    window: AverageWindow,
    weight: f64,
}

impl Default for Output {
    fn default() -> Self {
        Self {
            pan: Pan::default(),
            fader: LinearControl::default(),
            channels: Default::default(),
            window: AverageWindow::default(),
            weight: 0.0,
        }
    }
}

impl Output {
    pub fn prepare(&mut self, pan: f64, fader: f64, scale: f64) {
        self.pan.set(pan);
        self.fader.set(fader * 2.0);
        self.window
            .prepare(scale, self.channels.iter_mut().map(|ch| &mut ch.averages));
        self.weight = 0.0635 - scale * 0.0018436;
    }

    #[inline]
    pub fn process(&mut self, frame: [f64; 2], ramp: ramp::Ramp) -> [f64; 2] {
        let frame = self.pan.apply(frame, self.fader.gain(ramp) * 2.0, ramp);
        let window = self.window.advance();
        std::array::from_fn(|ch| {
            let darkened = self.channels[ch].darken(frame[ch], window, self.weight);
            purest::saturate(darkened)
        })
    }
}
