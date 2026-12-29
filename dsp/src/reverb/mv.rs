//! MV and MV2 use the same delays, damping and feedback at 44.1 kHz.
//! MV counts host samples. MV2 preserves that tuning at faster rates.

use super::{ReverseAllpass, STAGE_DELAYS};
use crate::{
    Kernel, Precision, math, noise, ramp,
    stages::{Depth, HISTORY_FRAMES, Selection},
};
use std::array;

const STAGES: usize = STAGE_DELAYS.len();

type Frame = [f64; 2];

#[derive(Debug, Clone, Copy)]
struct Settings {
    first_active: usize,
    first_damped: usize,
    feedback: f64,
    gain: f64,
}

impl Settings {
    fn new(&[depth, bright, regen, output, _]: &[f32; 5]) -> Self {
        // Depth adds stages from the short end. Both 26 and 27 run the
        // entire cascade, but only 27 can damp the longest delay.
        let depth = (f64::from(depth) * 27.0) as usize;
        let damp = ((1.0 - f64::from(bright)) * depth as f64) as usize;
        Self {
            first_active: STAGE_DELAYS.len().saturating_sub(depth),
            first_damped: STAGE_DELAYS.len() + 1 - damp,
            feedback: feedback_level(f64::from(regen)),
            gain: f64::from(output),
        }
    }
}

fn feedback_level(regen: f64) -> f64 {
    if regen > 0.99 {
        1.0
    } else if regen > 0.5 {
        0.5
    } else if regen > 0.25 {
        0.25
    } else if regen > 0.125 {
        0.125
    } else if regen > 0.0625 {
        0.0625
    } else {
        0.0
    }
}

/// The original MV runs the cascade once per host sample.
pub type Original = super::NativeReturn<Tank, crate::resample::Linear<4>>;

/// MV2 keeps the original delays at their 44.1 kHz durations.
#[derive(Debug, Default)]
pub struct Reverb {
    started: bool,
    output: crate::resample::Ramped<Tank, 5, crate::resample::Linear<4>>,
}

impl Kernel<5> for Reverb {
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            started: Default::default(),
            output: crate::Kernel::prepared(c),
        }
    }
    fn reset(&mut self) {
        self.started = false;
        self.output.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // Analysis pre-ringing reaches the tank before the leading
        // edge. Use the controls at the first real input for that
        // onset, keeping the filter history and host dry ramp intact.
        if !self.started
            && left
                .iter()
                .chain(right.iter())
                .any(|&x| noise::flush_tiny(x) != 0.)
        {
            self.output.prime(*params);
            self.started = true;
        }
        self.output.render(precision, rate, params, left, right);
    }
}

#[derive(Debug, Default)]
pub struct Tank {
    cascade: Cascade,
    excited: bool,
    gain: ramp::Control,
    noise: noise::Stereo,
}

impl Kernel<5> for Tank {
    fn reset(&mut self) {
        self.cascade.reset();
        self.excited = false;
        self.gain = ramp::Control::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let output = if self.excited || input != [0.; 2] {
                self.excited = true;
                let mut audible = self.cascade.select(settings, 1, rate);
                // Feedback switches between exact powers of two. Only
                // Output is a continuous gain after the loop.
                audible.gain = self.gain.at_rate(settings.gain, rate);
                self.cascade.process(input, &audible)
            } else {
                [0.; 2]
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[derive(Debug)]
struct Cascade {
    depth: Selection<STAGES>,
    damping: Selection<STAGES>,
    stages: [Stage; STAGES],
    clock: Suspensions,
    feedback: Frame,
}

impl Default for Cascade {
    fn default() -> Self {
        Self {
            depth: Selection::default(),
            damping: Selection::default(),
            stages: STAGE_DELAYS.map(Stage::new),
            clock: Suspensions::default(),
            feedback: [0.0; 2],
        }
    }
}

impl Cascade {
    fn reset(&mut self) {
        self.depth = Selection::default();
        self.damping = Selection::default();
        for stage in &mut self.stages {
            stage.reset();
        }
        self.feedback = [0.0; 2];
        self.clock = Suspensions::default();
    }

    /// A partially audible line is still running. Start the suspension
    /// clock only after its fade actually reaches zero.
    fn select(&mut self, mut settings: Settings, ticks: usize, rate: f64) -> Settings {
        settings.first_active = STAGES - self.depth.advance(STAGES - settings.first_active, rate);
        settings.first_damped = STAGES
            - self
                .damping
                .advance(STAGES.saturating_sub(settings.first_damped), rate);
        self.clock.advance(&mut self.stages, &settings, ticks);
        settings
    }

    // Isolate suspension accounting by stepping directly to each endpoint.
    #[cfg(test)]
    fn prepare(&mut self, params: &[f32; 5], ticks: usize) -> Settings {
        self.select(Settings::new(params), ticks, 1.)
    }

    fn process(&mut self, input: Frame, settings: &Settings) -> Frame {
        let mut frame = array::from_fn(|ch| (input[ch] + self.feedback[ch]).sin());
        // Increasing Depth adds longer delays before the short ones.
        for (index, stage) in self
            .stages
            .iter_mut()
            .enumerate()
            .skip(settings.first_active)
        {
            let n = STAGES - 1 - index;
            let before = frame;
            // Up to 26 simultaneous fades multiply in this cascade.
            // Ease both ends before applying the same weight on the
            // write and read paths. Retirement still uses elapsed ticks.
            let through = math::smoothstep(self.depth.through(n));
            frame = stage.allpass(frame, through);
            if index >= settings.first_damped {
                frame = math::mix(
                    frame,
                    stage.damp(frame),
                    math::smoothstep(self.damping.through(n)),
                );
            }
            frame = math::mix(before, frame, through);
        }
        // Feedback comes from the encoded signal before output gain.
        self.feedback = frame.map(|x| settle(x * settings.feedback));
        frame.map(|x| settle(x * settings.gain).clamp(-1.0, 1.0).asin())
    }
}

/// Count missed updates on changes to Depth. A single brief gap
/// freezes the line. Repeated short gaps can otherwise postpone one
/// echo indefinitely, even if the stage runs for a frame between gaps.
#[derive(Debug, Default)]
struct Suspensions {
    tick: usize,
    active: usize,
    lines: [Pause; STAGES],
    dampers: Depth<STAGES>,
}

impl Suspensions {
    fn advance(&mut self, stages: &mut [Stage; STAGES], settings: &Settings, ticks: usize) {
        let previous = STAGES - self.active;
        let first = settings.first_active;
        if first > previous {
            for pause in &mut self.lines[previous..first] {
                pause.stop(self.tick);
            }
        } else if first < previous {
            for (pause, stage) in self.lines[first..previous]
                .iter_mut()
                .zip(&mut stages[first..previous])
            {
                pause.resume(self.tick, stage);
            }
        }
        self.active = STAGES - first;
        self.tick = self.tick.wrapping_add(ticks);
        let count = STAGES.saturating_sub(settings.first_damped);
        self.dampers
            .advance(count, ticks, |i| stages[STAGES - 1 - i].previous = [0.; 2]);
    }
}

#[derive(Debug, Default)]
struct Pause {
    edge: usize,
    skipped: usize,
    written: usize,
}

impl Pause {
    fn stop(&mut self, now: usize) {
        let elapsed = now.wrapping_sub(self.edge);
        self.written = self.written.saturating_add(elapsed);
        self.edge = now;
    }

    fn resume(&mut self, now: usize, stage: &mut Stage) {
        let gap = now.wrapping_sub(self.edge);
        self.edge = now;
        // Only stop() can add writes. On the first activation there
        // is no saved audio and the time since reset is not a bypass.
        if self.written == 0 {
            return;
        }
        if gap >= HISTORY_FRAMES {
            stage.reset();
            self.skipped = 0;
            self.written = 0;
        } else {
            self.skipped += gap;
            if self.skipped >= HISTORY_FRAMES {
                // Everything written before this window has missed at
                // least 2,048 updates. Keep the more recent writes.
                stage.line.retain_recent(self.written);
                self.written = 0;
                self.skipped -= HISTORY_FRAMES;
            }
        }
    }
}

// Without a noise floor in the loop a tail can reach the subnormal
// range. Leave room for the two half-gain paths on the next pass.
#[inline]
fn settle(value: f64) -> f64 {
    if value.abs() < f64::MIN_POSITIVE * 16. {
        0.
    } else {
        value
    }
}

#[derive(Debug)]
struct Stage {
    line: ReverseAllpass,
    previous: Frame,
}

impl Stage {
    fn new(delay: usize) -> Self {
        Self {
            line: ReverseAllpass::new(delay, delay),
            previous: [0.0; 2],
        }
    }

    fn reset(&mut self) {
        self.line.reset();
        self.previous = [0.0; 2];
    }

    fn allpass(&mut self, input: Frame, through: f64) -> Frame {
        // Ramping only the output moves the edge one delay later, when
        // the first full-level write returns. Taper the recording too.
        self.line
            .process_stored(input, 0.5, |x| settle(x * through))
    }

    fn damp(&mut self, frame: Frame) -> Frame {
        let previous = std::mem::replace(&mut self.previous, frame.map(settle));
        array::from_fn(|ch| settle((frame[ch] + previous[ch]) * 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allpass_reads_the_requested_delay_and_resets_in_place() {
        let mut stage = Stage::new(2);
        let storage = stage.line.samples.as_ptr();
        for _ in 0..2 {
            assert_eq!(stage.allpass([1.0, -0.5], 1.), [0.5, -0.25]);
            assert_eq!(stage.allpass([0.0; 2], 1.), [0.0; 2]);
            assert_eq!(stage.allpass([0.0; 2], 1.), [0.75, -0.375]);
            stage.reset();
            assert_eq!(stage.line.samples.as_ptr(), storage);
        }
    }

    #[test]
    fn a_brief_bypass_freezes_both_the_delay_and_the_damper() {
        let params = [0.08, 0., 0., 1., 1.];
        let mut uninterrupted = Cascade::default();
        let active = uninterrupted.prepare(&params, 2200);
        let mut paused = Cascade::default();
        let start = paused.prepare(&params, 1);
        let input = [0.5, -0.25];
        assert_eq!(
            paused.process(input, &start),
            uninterrupted.process(input, &active)
        );
        let bypass = paused.prepare(&[0., 0., 0., 1., 1.], 31);
        for _ in 0..31 {
            paused.process([-0.75, 0.6], &bypass);
        }
        let resumed = paused.prepare(&params, 2199);
        let mut heard_echo = false;
        for tick in 1..2200 {
            let expected = uninterrupted.process([0.; 2], &active);
            assert_eq!(paused.process([0.; 2], &resumed), expected);
            heard_echo |= tick > 2 && expected[0] != 0.;
        }
        assert!(heard_echo);
    }

    const ONE_STAGE: [f32; 5] = [0.04, 1., 0., 1., 1.];

    fn bypass(cascade: &mut Cascade, ticks: usize) {
        let bypass = cascade.prepare(&[0., 1., 0., 1., 1.], ticks);
        for _ in 0..ticks {
            cascade.process([0.; 2], &bypass);
        }
    }

    #[test]
    fn a_delay_expires_only_after_missing_the_full_hold() {
        for (gap, expected) in [(2047, (0.5_f64.sin() * 0.75).asin()), (2048, 0.)] {
            let mut cascade = Cascade::default();
            let start = cascade.prepare(&ONE_STAGE, 1);
            cascade.process([0.5, 0.], &start);
            bypass(&mut cascade, gap);
            let resumed = cascade.prepare(&ONE_STAGE, 2088);
            for _ in 0..2087 {
                assert_eq!(cascade.process([0.; 2], &resumed), [0.; 2]);
            }
            assert_eq!(
                cascade.process([0.; 2], &resumed),
                [expected, 0.],
                "gap {gap}"
            );
        }
    }

    #[test]
    fn silence_before_the_first_delay_update_cannot_shift_its_expiry() {
        let render = |lead| {
            let mut cascade = Cascade::default();
            bypass(&mut cascade, lead);
            let start = cascade.prepare(&ONE_STAGE, 1);
            cascade.process([0.5, 0.], &start);
            for _ in 0..25 {
                bypass(&mut cascade, 127);
                let active = cascade.prepare(&ONE_STAGE, 1);
                cascade.process([0.; 2], &active);
            }
            let resumed = cascade.prepare(&ONE_STAGE, 2088);
            (0..2088)
                .map(|_| cascade.process([0.; 2], &resumed))
                .collect::<Vec<_>>()
        };
        let expected = render(0);
        for lead in [512, 1024, 2047, 2048] {
            for (i, (a, b)) in expected.iter().zip(render(lead)).enumerate() {
                assert_eq!(*a, b, "lead {lead}, tick {i}");
            }
        }
    }

    #[test]
    fn sparse_updates_keep_a_recent_impulse_but_discard_an_older_one() {
        let mut cascade = Cascade::default();
        let start = cascade.prepare(&ONE_STAGE, 1);
        cascade.process([0.5, 0.], &start);
        for i in 0..64 {
            bypass(&mut cascade, 127);
            let active = cascade.prepare(&ONE_STAGE, 1);
            cascade.process([0., if i == 47 { -0.25 } else { 0. }], &active);
        }
        // The right impulse has advanced 17 slots, including its write.
        let resumed = cascade.prepare(&ONE_STAGE, 4096);
        for i in 0..4096 {
            let expected = if i == 2088 - 17 {
                (-0.25_f64.sin() * 0.75).asin()
            } else {
                0.
            };
            assert_eq!(
                cascade.process([0.; 2], &resumed),
                [0., expected],
                "tick {i}"
            );
        }
    }

    #[test]
    fn enabling_damping_after_a_long_gap_keeps_the_active_delay() {
        let mut cascade = Cascade::default();
        let settings = cascade.prepare(&[0.08, 0., 0., 1., 1.], 1);
        cascade.process([0.5, -0.25], &settings);
        let bright = cascade.prepare(&[0.08, 1., 0., 1., 1.], 2048);
        for _ in 0..2048 {
            cascade.process([0.; 2], &bright);
        }
        let resumed = cascade.prepare(&[0.08, 0., 0., 1., 1.], 40);
        for _ in 0..39 {
            assert_eq!(cascade.process([0.; 2], &resumed), [0.; 2]);
        }
        assert_ne!(cascade.process([0.; 2], &resumed), [0.; 2]);
    }

    #[test]
    fn depth_selects_a_suffix_and_only_full_depth_can_damp_every_stage() {
        for depth in 0..=27 {
            let control = ((depth as f32 + 0.5) / 27.0).min(1.0);
            let mut cascade = Cascade::default();
            let settings = cascade.prepare(&[control, 0.0, 0.0, 1.0, 1.0], 1);
            cascade.process([0.5, -0.25], &settings);
            for (index, stage) in cascade.stages.iter().enumerate() {
                let stage_number = STAGE_DELAYS.len() - index;
                assert_eq!(stage.line.write == 0, depth >= stage_number);
                assert_eq!(stage.previous != [0.0; 2], depth > stage_number);
            }
        }
    }

    #[test]
    fn a_long_tail_dies_before_its_half_gain_goes_subnormal() {
        let mut stage = Stage::new(1);
        stage.allpass([0.25, -0.25], 1.);
        for _ in 0..1100 {
            let out = stage.allpass([0.; 2], 1.);
            assert!(out.iter().all(|x| !x.is_subnormal()));
        }
        assert_eq!(stage.allpass([0.; 2], 1.), [0.; 2]);
    }
}
