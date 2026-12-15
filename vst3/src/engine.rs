//! Private render memory. All allocation and resets happen outside `process()`.
#![forbid(unsafe_code)]

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};

use airwindows_dsp::{Descriptor, Effect, bypass::DryDelay};

use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Precision {
    Single,
    Double,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Buses {
    pub(crate) input: bool,
    pub(crate) output: bool,
}

impl Buses {
    pub(crate) const STEREO: Self = Self {
        input: true,
        output: true,
    };
}

/// Cache a future automation point by value. Never retain a host queue.
#[derive(Clone, Copy)]
pub(crate) enum Cursor {
    Start,
    Pending {
        index: i32,
        offset: usize,
        value: f64,
    },
    Done,
}

// Retain a failed instance until the host resets or deactivates it so that
// a failure cannot free its buffers on the render thread.
struct ActiveEffect {
    effect: Box<dyn Effect>,
    failed: bool,
}

pub(crate) struct Engine {
    active: Option<ActiveEffect>,
    rate: f64,
    pub(crate) precision: Precision,
    pub(crate) buses: Option<Buses>,
    params: Box<[f32]>,
    pub(crate) cursors: Box<[Cursor]>,
    pub(crate) left: Vec<f64>,
    pub(crate) right: Vec<f64>,
    delay: DryDelay,
    dry: Vec<[f64; 2]>,
}

impl Engine {
    pub(crate) fn new(desc: &Descriptor) -> Self {
        Self {
            active: None,
            rate: 44_100.0,
            precision: Precision::Single,
            buses: None,
            params: vec![0.0; desc.params.len()].into_boxed_slice(),
            cursors: vec![Cursor::Start; desc.params.len() + 1].into_boxed_slice(),
            left: vec![],
            right: vec![],
            delay: DryDelay::default(),
            dry: vec![],
        }
    }

    pub(crate) fn setup(&mut self, rate: f64, frames: usize, latency: u32, precision: Precision) {
        self.rate = rate;
        self.precision = precision;
        self.delay = DryDelay::new(latency);
        self.dry.resize(frames, [0.0; 2]);
        self.left.resize(frames, 0.0);
        self.right.resize(frames, 0.0);
    }

    pub(crate) fn activate(&mut self, desc: &Descriptor) -> bool {
        self.delay.reset();
        self.active = catch_unwind(desc.create).ok().map(|effect| ActiveEffect {
            effect,
            failed: false,
        });
        self.active.is_some()
    }

    pub(crate) fn deactivate(&mut self) {
        self.active = None;
        self.delay.reset();
    }

    /// VST3 can stop and restart processing on the audio thread without
    /// reactivation. Reset existing buffers without destroying the effect.
    pub(crate) fn stop(&mut self) -> bool {
        self.delay.reset();
        let Some(active) = &mut self.active else {
            return true;
        };
        active.failed = catch_unwind(AssertUnwindSafe(|| active.effect.reset())).is_err();
        !active.failed
    }

    /// Feed the dry delay on wet blocks too, so a bypass switch is aligned
    /// with the last processed samples even at a block boundary.
    pub(crate) fn render(&mut self, state: &State, segment: Range<usize>) -> bool {
        let Some(active) = &mut self.active else {
            return false;
        };
        if active.failed {
            return false;
        }
        // A UI update arriving between automation segments belongs to
        // the next block. Hold the setup value and dry delay together.
        let setup = state.desc.setup_parameter();
        for (id, value) in self.params.iter_mut().enumerate() {
            if segment.start == 0 || setup != Some(id) {
                *value = state.get(id as u32);
            }
        }
        if segment.start == 0 && setup.is_some() {
            self.delay
                .set_latency(state.desc.configured_latency(self.rate, |i| self.params[i]));
        }
        let bypass = state.get(state.bypass_id()) >= 0.5;
        let left = &mut self.left[segment.clone()];
        let right = &mut self.right[segment];
        if bypass {
            self.delay
                .capture(left, right, |i, frame| self.dry[i] = frame);
        } else {
            self.delay.advance(left, right);
        }
        // Keep DSP history advancing even during bypass.
        // A failed render may have changed both buffers and the effect.
        // Stop it here and require a successful reset before using it again.
        let result = catch_unwind(AssertUnwindSafe(|| match self.precision {
            Precision::Single => active
                .effect
                .process_f32(self.rate, &self.params, left, right),
            Precision::Double => active.effect.process(self.rate, &self.params, left, right),
        }));
        if result.is_err() {
            active.failed = true;
            return false;
        }

        if bypass {
            for (&dry, (l, r)) in self.dry.iter().zip(left.iter_mut().zip(right.iter_mut())) {
                [*l, *r] = dry;
            }
        } else {
            for sample in left.iter_mut().chain(right.iter_mut()) {
                if !sample.is_normal() {
                    *sample = 0.0;
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_catalog::CATALOG;

    #[test]
    fn reactivation_starts_with_a_fresh_instance_and_preserves_parameters() {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == "Slew4")
            .expect("Slew4 test fixture must exist");
        let state = State::new(desc);
        state.set(0, 0.875);
        let mut engine = Engine::new(desc);
        engine.setup(48_000.0, 4, desc.latency_at(48_000.0), Precision::Double);
        let mut render = || {
            assert!(!engine.render(&state, 0..4));
            assert!(engine.activate(desc));
            engine.left.copy_from_slice(&[0.75, -0.5, 0.125, 0.2]);
            engine.right.fill(-0.75);
            assert!(engine.render(&state, 0..4));
            engine.deactivate();
            engine.left.clone()
        };
        assert_eq!(render(), render());
        assert_eq!(state.get(0), 0.875);
    }

    #[test]
    fn setup_changes_wait_for_the_next_block_even_during_automation() {
        let desc = CATALOG.iter().find(|d| d.name == "Madoggy").unwrap();
        let state = State::new(desc);
        state.set(state.bypass_id(), 1.0);
        let mut engine = Engine::new(desc);
        engine.setup(
            48_000.0,
            128,
            desc.max_latency_at(48_000.0),
            Precision::Double,
        );
        assert!(engine.activate(desc));
        engine.left.fill(0.75);
        engine.right.fill(-0.25);
        assert!(engine.render(&state, 0..53));
        state.set(2, 0.0);
        assert!(engine.render(&state, 53..128));
        assert_eq!(engine.left[..80], [0.0; 80]);
        assert_eq!(engine.left[80..], [0.75; 48]);
        engine.left.fill(0.25);
        assert!(engine.render(&state, 0..128));
        assert_eq!(engine.left, [0.25; 128]);
        state.set(2, 1.0);
        assert!(engine.render(&state, 0..128));
        assert_eq!(engine.left[..84], [0.0; 84]);
        assert_eq!(engine.left[84..], [0.25; 44]);
    }

    #[test]
    fn switching_bypass_mid_block_keeps_both_histories_current() {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == "Slew4")
            .expect("Slew4 test fixture must exist");
        let state = State::new(desc);
        let bypass = state.bypass_id();
        for precision in [Precision::Single, Precision::Double] {
            let input = [0.5, -0.25, 0.75, 0.625, -0.125, 0.5, -0.5, 0.25];
            let mut engine = Engine::new(desc);
            engine.setup(48_000.0, input.len(), desc.latency_at(48_000.0), precision);
            assert!(engine.activate(desc));
            engine.left.copy_from_slice(&input);
            let inverted = input.map(|x| -x);
            engine.right.copy_from_slice(&inverted);
            assert!(engine.render(&state, 0..3));
            state.set(bypass, 1.0);
            assert!(engine.render(&state, 3..6));
            assert_eq!(engine.left[3..6], input[1..4]);
            assert_eq!(engine.right[3..6], inverted[1..4]);
            state.set(bypass, 0.0);
            assert!(engine.render(&state, 6..8));
            let mut left = input;
            let mut right = inverted;
            let mut reference = (desc.create)();
            if precision == Precision::Single {
                reference.process_f32(48_000.0, &[state.get(0)], &mut left, &mut right);
            } else {
                reference.process(48_000.0, &[state.get(0)], &mut left, &mut right);
            }
            assert_eq!(engine.left[6..], left[6..]);
            assert_eq!(engine.right[6..], right[6..]);
        }
    }

    #[test]
    fn bypass_keeps_long_delays_aligned_across_blocks_and_clears_on_stop() {
        const BLOCK: usize = 127;
        let desc = CATALOG
            .iter()
            .find(|d| d.name == "SampleUndelay")
            .expect("SampleUndelay test fixture must exist");
        let state = State::new(desc);
        state.set(state.bypass_id(), 1.0);
        let mut engine = Engine::new(desc);
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let latency = desc.latency_at(rate);
            engine.setup(rate, BLOCK, latency, Precision::Double);
            assert!(engine.activate(desc));
            for impulse in [true, false] {
                for start in (0..latency as usize + BLOCK).step_by(BLOCK) {
                    engine.left.fill(0.0);
                    engine.right.fill(0.0);
                    if impulse && start == 0 {
                        engine.left[0] = 1.0;
                    }
                    // Leave a second impulse pending when playback stops.
                    if impulse && start < latency as usize && start + BLOCK >= latency as usize {
                        engine.right[BLOCK - 1] = 1.0;
                    }
                    assert!(engine.render(&state, 0..BLOCK));
                    for i in 0..BLOCK {
                        let dry = if impulse && start + i == latency as usize {
                            1.0
                        } else {
                            0.0
                        };
                        assert_eq!(engine.left[i], dry);
                        assert_eq!(engine.right[i], 0.0);
                    }
                }
                assert!(engine.stop());
            }
        }
    }
}
