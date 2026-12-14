//! MV and MV2 run the same stereo all-pass cascade. MV2 clocks it at a
//! lower rate and interpolates before mixing with the full-rate dry signal.

use std::array;

type Frame = [f64; 2];

// Longest to shortest, matching the original A through Z stages.
const DELAYS: [usize; 26] = [
    7573, 7307, 7177, 6907, 6779, 6521, 5981, 5563, 5297, 4903, 4759, 4489, 4391, 4229, 4153, 3989,
    3659, 3407, 3251, 2999, 2917, 2749, 2503, 2423, 2146, 2088,
];

pub(crate) struct Settings {
    first_active: usize,
    first_damped: usize,
    feedback: f64,
    gain: f64,
    pub(crate) wet: f64,
}

impl Settings {
    pub(crate) fn new(&[depth, bright, regen, output, wet]: &[f32; 5]) -> Self {
        // Depth adds stages from the short end. Both 26 and 27 run the
        // entire cascade, but only 27 can damp the longest delay.
        let depth = (f64::from(depth) * 27.0) as usize;
        let damp = ((1.0 - f64::from(bright)) * depth as f64) as usize;
        Self {
            first_active: DELAYS.len().saturating_sub(depth),
            first_damped: DELAYS.len() + 1 - damp,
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
pub(crate) struct Cascade {
    stages: [Stage; DELAYS.len()],
    feedback: Frame,
}

impl Default for Cascade {
    fn default() -> Self {
        Self {
            stages: DELAYS.map(Stage::new),
            feedback: [0.0; 2],
        }
    }
}

impl Cascade {
    pub(crate) fn reset(&mut self) {
        for stage in &mut self.stages {
            stage.reset();
        }
        self.feedback = [0.0; 2];
    }

    pub(crate) fn process(&mut self, input: Frame, settings: &Settings) -> Frame {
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
        self.feedback = frame.map(|x| x * settings.feedback);
        frame.map(|x| (x * settings.gain).clamp(-1.0, 1.0).asin())
    }
}

#[derive(Debug)]
struct Stage {
    history: Box<[Frame]>,
    write: usize,
    previous: Frame,
}

impl Stage {
    fn new(delay: usize) -> Self {
        Self {
            // The read cursor wraps through both 0 and delay.
            history: vec![[0.0; 2]; delay + 1].into_boxed_slice(),
            write: 1,
            previous: [0.0; 2],
        }
    }

    fn reset(&mut self) {
        self.history.fill([0.0; 2]);
        self.write = 1;
        self.previous = [0.0; 2];
    }

    fn allpass(&mut self, input: Frame) -> Frame {
        let read = self.write.checked_sub(1).unwrap_or(self.history.len() - 1);
        let delayed = self.history[read];
        let stored = array::from_fn(|ch| input[ch] - delayed[ch] * 0.5);
        self.history[self.write] = stored;
        self.write = read;
        array::from_fn(|ch| stored[ch] * 0.5 + delayed[ch])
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
        let storage = stage.history.as_ptr();
        for _ in 0..2 {
            assert_eq!(stage.allpass([1.0, -0.5]), [0.5, -0.25]);
            assert_eq!(stage.allpass([0.0; 2]), [0.0; 2]);
            assert_eq!(stage.allpass([0.0; 2]), [0.75, -0.375]);
            stage.reset();
            assert_eq!(stage.history.as_ptr(), storage);
        }
    }

    #[test]
    fn depth_selects_a_suffix_and_only_full_depth_can_damp_every_stage() {
        for depth in 0..=27 {
            let control = ((depth as f32 + 0.5) / 27.0).min(1.0);
            let settings = Settings::new(&[control, 0.0, 0.0, 1.0, 1.0]);
            let mut cascade = Cascade::default();
            cascade.process([0.5, -0.25], &settings);
            for (index, stage) in cascade.stages.iter().enumerate() {
                let stage_number = DELAYS.len() - index;
                assert_eq!(stage.write == 0, depth >= stage_number);
                assert_eq!(stage.previous != [0.0; 2], depth > stage_number);
            }
        }
    }
}
