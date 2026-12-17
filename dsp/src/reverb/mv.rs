//! MV and MV2 run the same stereo all-pass cascade. MV2 clocks it at a
//! lower rate and interpolates before mixing with the full-rate dry signal.

use super::{ReverseAllpass, STAGE_DELAYS};
use std::array;

type Frame = [f64; 2];

#[derive(Debug)]
pub struct Settings {
    first_active: usize,
    first_damped: usize,
    feedback: f64,
    gain: f64,
    pub wet: f64,
}

impl Settings {
    pub fn new(&[depth, bright, regen, output, wet]: &[f32; 5]) -> Self {
        // Depth adds stages from the short end. Both 26 and 27 run the
        // entire cascade, but only 27 can damp the longest delay.
        let depth = (f64::from(depth) * 27.0) as usize;
        let damp = ((1.0 - f64::from(bright)) * depth as f64) as usize;
        Self {
            first_active: STAGE_DELAYS.len().saturating_sub(depth),
            first_damped: STAGE_DELAYS.len() + 1 - damp,
            feedback: feedback_level(f64::from(regen)),
            gain: f64::from(output),
            wet: f64::from(wet),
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

#[derive(Debug)]
pub struct Cascade {
    stages: [Stage; STAGE_DELAYS.len()],
    feedback: Frame,
}

impl Default for Cascade {
    fn default() -> Self {
        Self {
            stages: STAGE_DELAYS.map(Stage::new),
            feedback: [0.0; 2],
        }
    }
}

impl Cascade {
    pub fn reset(&mut self) {
        for stage in &mut self.stages {
            stage.reset();
        }
        self.feedback = [0.0; 2];
    }

    pub fn process(&mut self, input: Frame, settings: &Settings) -> Frame {
        let mut frame = array::from_fn(|ch| (input[ch] + self.feedback[ch]).sin());
        // Skipped all-passes and bypassed dampers retain their history.
        for (index, stage) in self
            .stages
            .iter_mut()
            .enumerate()
            .skip(settings.first_active)
        {
            frame = stage.allpass(frame);
            if index >= settings.first_damped {
                frame = stage.damp(frame);
            }
        }
        // Feedback comes from the encoded signal before output gain.
        self.feedback = frame.map(|x| settle(x * settings.feedback));
        frame.map(|x| (x * settings.gain).clamp(-1.0, 1.0).asin())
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

    fn allpass(&mut self, input: Frame) -> Frame {
        self.line.process_stored(input, 0.5, settle)
    }

    fn damp(&mut self, frame: Frame) -> Frame {
        let previous = std::mem::replace(&mut self.previous, frame);
        array::from_fn(|ch| (frame[ch] + previous[ch]) * 0.5)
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
            assert_eq!(stage.allpass([1.0, -0.5]), [0.5, -0.25]);
            assert_eq!(stage.allpass([0.0; 2]), [0.0; 2]);
            assert_eq!(stage.allpass([0.0; 2]), [0.75, -0.375]);
            stage.reset();
            assert_eq!(stage.line.samples.as_ptr(), storage);
        }
    }

    #[test]
    fn bypass_freezes_both_the_delay_and_the_damper() {
        let active = Settings::new(&[0.08, 0.0, 0.0, 1.0, 1.0]);
        let bypass = Settings::new(&[0.0, 0.0, 0.0, 1.0, 1.0]);
        let mut uninterrupted = Cascade::default();
        let mut paused = Cascade::default();
        let mut heard_echo = false;
        for tick in 0..2200 {
            if tick == 1 {
                for _ in 0..31 {
                    paused.process([-0.75, 0.6], &bypass);
                }
            }
            let input = if tick == 0 { [0.5, -0.25] } else { [0.0; 2] };
            let expected = uninterrupted.process(input, &active);
            assert_eq!(paused.process(input, &active), expected);
            heard_echo |= tick > 2 && expected[0] != 0.0;
        }
        assert!(heard_echo);
    }

    #[test]
    fn depth_selects_a_suffix_and_only_full_depth_can_damp_every_stage() {
        for depth in 0..=27 {
            let control = ((depth as f32 + 0.5) / 27.0).min(1.0);
            let settings = Settings::new(&[control, 0.0, 0.0, 1.0, 1.0]);
            let mut cascade = Cascade::default();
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
        stage.allpass([0.25, -0.25]);
        for _ in 0..1100 {
            let out = stage.allpass([0.; 2]);
            assert!(out.iter().all(|x| !x.is_subnormal()));
        }
        assert_eq!(stage.allpass([0.; 2]), [0.; 2]);
    }
}
