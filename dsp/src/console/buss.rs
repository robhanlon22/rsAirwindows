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
    tape::Dark,
};

#[derive(Debug, Default)]
struct Cut {
    bank: Bank<3>,
    control: f64,
    amount: f64,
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
    #[inline(always)]
    fn tune<const RAMP: bool>(&mut self, control: f64, distance: f64, pass: Pass, rate: f64) {
        self.amount = super::engagement(distance);
        if self.rate == rate && self.control == control && self.bank.holds_target() {
            return;
        }
        self.control = control;
        self.rate = rate;
        let frequency = ((control.powf(3.0) * 24000.0 + 10.0) / rate).min(0.495);
        self.bank.retune::<RAMP>(frequency, THREE, pass);
    }

    #[inline(always)]
    fn process<const LIMIT: u16>(
        &mut self,
        position: Stage,
        input: [f64; 2],
        ramp: ramp::Ramp,
    ) -> [f64; 2] {
        let index = position as usize;
        // The three cuts are distributed around the nonlinear stages.
        // Each section mixes its own dry input exactly once per sample.
        let mix = self.fade[index].toward(self.amount, self.rate);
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
    fn tune<const RAMP: bool>(
        &mut self,
        highpass: f64,
        lowpass: f64,
        lowpass_distance: f64,
        rate: f64,
    ) {
        self.highpass
            .tune::<RAMP>(highpass, highpass, Pass::High, rate);
        self.lowpass
            .tune::<RAMP>(lowpass, lowpass_distance, Pass::Low, rate);
    }

    pub fn tune_h(&mut self, highpass: f64, lowpass: f64, rate: f64) {
        self.tune::<true>(highpass, lowpass, 1. - lowpass, rate);
    }

    /// The outer control ramp has already supplied the value for each
    /// design tick. Every stage uses the endpoint for this entire run.
    pub fn tune_h_edit(&mut self, highpass: f64, lowpass: f64, rate: f64) {
        self.tune::<false>(highpass, lowpass, 1. - lowpass, rate);
    }

    /// A second equal design tick still retires quiet cut histories.
    pub fn settle_x(&mut self) {
        // The gates and fader can mute the later sections. A check at
        // the block boundary keeps them from retaining subnormal state.
        for cut in [&mut self.highpass, &mut self.lowpass] {
            if cut.amount > 0. {
                for state in &mut cut.bank.stages {
                    state.settle();
                }
            }
        }
    }

    /// One-tick edits reach the new coefficients immediately. Longer
    /// blocks keep the original interpolation between settings.
    pub fn tune_x<const RAMP: bool>(&mut self, highpass: f32, lowpass: f32, rate: f64) {
        self.settle_x();
        self.tune::<RAMP>(
            f64::from(highpass),
            1.0 - f64::from(lowpass),
            f64::from(lowpass),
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
    tuning: [f64; 2],
    threshold: f64,
    fast_step: f64,
    slow_step: f64,
}

impl Compressor {
    pub fn prepare(&mut self, threshold: f64, scale: f64, frames: usize, quiet: bool) {
        if self.tuning != [threshold, scale] {
            self.tuning = [threshold, scale];
            let amount = 1.0 - threshold;
            self.threshold = amount.powf(6.0) * 8.0;
            self.fast_step = (amount.powf(12.360679774997898) / scale).clamp(1e-05, 1.0);
            self.slow_step = (amount.powf(10.0) / scale).clamp(1e-05, 1.0);
        }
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
    }

    #[inline]
    pub fn process(&mut self, frame: [f64; 2]) -> [f64; 2] {
        if self.threshold == 0.0 {
            #[cfg(feature = "meters")]
            super::meter::buss(crate::math::peak(frame), None);
            return frame;
        }
        let driven = frame.map(|x| x * (self.threshold * 0.5 + 1.0));
        let peak = driven[0].abs().max(driven[1].abs());
        let fast = self.fast.sample(peak, self.fast_step, 1.0);
        let slow = self.slow.sample(peak, self.slow_step, 1.0);
        #[cfg(feature = "meters")]
        super::meter::buss(crate::math::peak(frame), Some([fast, slow]));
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
    averages: Dark,
}

impl Slew {
    fn darken(&mut self, input: f64, weight: f64) -> f64 {
        let dark = self.averages.process(input);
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
    weight: f64,
}

impl Default for Output {
    fn default() -> Self {
        Self {
            pan: Pan::default(),
            fader: LinearControl::default(),
            channels: Default::default(),
            weight: 0.0,
        }
    }
}

impl Output {
    pub fn prepare(&mut self, pan: f64, fader: f64, scale: f64) {
        self.pan.set(pan);
        self.fader.set(fader * 2.0);
        self.weight = 0.0635 - scale * 0.0018436;
    }

    #[inline]
    pub fn process(&mut self, frame: [f64; 2], ramp: ramp::Ramp) -> [f64; 2] {
        let frame = self.pan.apply(frame, self.fader.gain(ramp) * 2.0, ramp);
        super::meter::sample(std::array::from_fn(|ch| {
            let darkened = self.channels[ch].darken(frame[ch], self.weight);
            let output = purest::saturate(darkened);
            #[cfg(feature = "meters")]
            super::meter::clipped(frame[ch], output);
            output
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_and_edited_cuts_match_a_fresh_design_after_partial_ramps() {
        let mut cached = Cuts::default();
        let mut reference = Cuts::default();
        for rate in [96_000., 44_100., 48_000.] {
            for (hi, lo, tail, edit) in [
                (0.1, 0.75, 0, false),
                (0.4, 0.3, 13, false),
                (0.4, 0.3, 0, false),
                (0.4, 0.6, 0, true),
                (0.4, 0.6, 0, true),
                (0.4, 0.6, 0, false),
                (0.0, 1.0, 0, true),
            ] {
                // Force a redesign while keeping both independent audio histories.
                reference.lowpass.rate = 0.;
                reference.highpass.rate = 0.;
                reference.tune_h(hi, lo, rate);
                if edit {
                    cached.tune_h_edit(hi, lo, rate);
                } else {
                    cached.tune_h(hi, lo, rate);
                }
                let mut tail = tail;
                let span = ramp::Span::take(&mut tail, 17);
                for (_, step) in span.mono_frames(&mut [0.; 17]) {
                    let step = if edit { ramp::Ramp::END } else { step };
                    let mut frame = [0.375, -0.125];
                    for stage in [Stage::Input, Stage::Middle, Stage::Output] {
                        let expected = reference.process_h(stage, frame, step);
                        frame = cached.process_h(stage, frame, step);
                        assert_eq!(frame.map(f64::to_bits), expected.map(f64::to_bits));
                    }
                }
            }
        }
    }
}
