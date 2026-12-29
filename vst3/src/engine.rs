//! Private render memory. All allocation and resets happen outside `process()`.
#![forbid(unsafe_code)]

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};

use airwindows_dsp::{Descriptor, Effect, bypass::DryDelay};

use crate::state::{ActivePreset, State};
use airwindows_vst3_core::automation::Track;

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

// Retain a failed instance until the host resets or deactivates it so that
// a failure cannot free its buffers on the render thread.
struct ActiveEffect {
    effect: Box<dyn Effect>,
    failed: bool,
}

pub(crate) struct Engine {
    pub(super) feed: Option<std::sync::Arc<airwindows_panel::Feed>>,
    pub(crate) preset: ActivePreset,
    active: Option<ActiveEffect>,
    rate: f64,
    pub(crate) precision: Precision,
    pub(crate) buses: Option<Buses>,
    params: Box<[f32]>,
    pub(crate) cursors: Box<[Track]>,
    pub(crate) left: Vec<f64>,
    pub(crate) right: Vec<f64>,
    delay: DryDelay,
    dry: Vec<[f64; 2]>,
    bypassed: Vec<bool>,
    wet_start: usize,
    dry_frames: usize,
}

impl Engine {
    pub(crate) fn new(desc: &Descriptor) -> Self {
        Self {
            feed: None,
            preset: ActivePreset::default(),
            active: None,
            rate: 44_100.0,
            precision: Precision::Single,
            buses: None,
            params: vec![0.0; desc.params.len()].into_boxed_slice(),
            cursors: vec![Track::START; desc.params.len() + 1].into_boxed_slice(),
            left: vec![],
            right: vec![],
            delay: DryDelay::default(),
            dry: vec![],
            bypassed: vec![],
            wet_start: 0,
            dry_frames: 0,
        }
    }

    // VST3 setup belongs to the inactive component. Even after a stop,
    // the active kernel and bypass line still belong to the old setup.
    #[must_use]
    pub(crate) fn setup(
        &mut self,
        rate: f64,
        frames: usize,
        latency: u32,
        precision: Precision,
    ) -> bool {
        if self.active.is_some() {
            return false;
        }
        self.rate = rate;
        self.precision = precision;
        self.delay = DryDelay::new(latency);
        self.dry.resize(frames, [0.0; 2]);
        self.bypassed.resize(frames, false);
        self.left.resize(frames, 0.0);
        self.right.resize(frames, 0.0);
        true
    }

    pub(crate) fn activate(&mut self, desc: &Descriptor) -> bool {
        self.delay.reset();
        let rate = self.rate;
        let activate = desc.activate;
        self.active = catch_unwind(|| activate(rate))
            .ok()
            .map(|effect| ActiveEffect {
                effect: airwindows_panel::Feed::observe(self.feed.as_ref(), effect),
                failed: false,
            });
        self.active.is_some()
    }

    pub(crate) fn ready(&self) -> bool {
        self.active.as_ref().is_some_and(|effect| !effect.failed)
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

    /// The host calls once for each automation interval, in order.
    /// Bypass and control echoes must not shorten block-dependent DSP ramps.
    pub(crate) fn render(&mut self, state: &State, segment: Range<usize>, frames: usize) -> bool {
        let setup = state.desc.setup_parameter();
        let at = segment.start;
        if at == 0 {
            self.wet_start = 0;
            self.dry_frames = 0;
        }
        for id in 0..self.params.len() {
            // A setup edit arriving mid-block belongs to the next block.
            if at != 0 && setup == Some(id) {
                continue;
            }
            let value = state.get(id as u32);
            if self.params[id] != value && self.wet_start != at {
                // Flush once, before overwriting the first changed control.
                if !self.render_wet(at, frames) {
                    return false;
                }
                self.wet_start = at;
            }
            self.params[id] = value;
        }
        if at == 0 && setup.is_some() {
            self.delay
                .set_latency(state.desc.configured_latency(self.rate, |i| self.params[i]));
        }

        // Keep the dry delay current even while the wet output is audible.
        let bypass = state.get(state.bypass_id()) >= 0.5;
        let left = &self.left[segment.clone()];
        let right = &self.right[segment.clone()];
        self.bypassed[segment.clone()].fill(bypass);
        if bypass {
            self.dry_frames += segment.len();
            self.delay
                .capture(left, right, |i, frame| self.dry[at + i] = frame);
        } else {
            self.delay.advance(left, right);
        }
        segment.end < frames || self.render_wet(frames, frames)
    }

    fn render_wet(&mut self, end: usize, frames: usize) -> bool {
        let Some(active) = &mut self.active else {
            return false;
        };
        if active.failed {
            return false;
        }
        let segment = self.wet_start..end;
        // Keep DSP history advancing even during bypass.
        // A failed render may have changed both buffers and the effect.
        // Stop it here and require a successful reset before using it again.
        let result = catch_unwind(AssertUnwindSafe(|| {
            if end < frames {
                // At the first wet split both channels still hold the entire
                // input. Match DSP entry for doubles and already widened floats.
                if segment.start == 0 {
                    let mut input = self.left[..frames]
                        .iter()
                        .zip(&self.right[..frames])
                        .map(|(&l, &r)| [l, r].map(airwindows_dsp::Precision::double_input));
                    active.effect.scan_block(&mut input);
                }
                active.effect.set_block_tail(frames - end);
            }
            let left = &mut self.left[segment.clone()];
            let right = &mut self.right[segment.clone()];
            match self.precision {
                Precision::Single => {
                    active
                        .effect
                        .process_widened_f32(self.rate, &self.params, left, right);
                }
                Precision::Double => active.effect.process(self.rate, &self.params, left, right),
            }
        }));
        if result.is_err() {
            active.failed = true;
            return false;
        }

        // Select delayed dry samples only after the wet history has advanced.
        let dry = std::mem::take(&mut self.dry_frames);
        let left = &mut self.left[segment.clone()];
        let right = &mut self.right[segment.clone()];
        if dry == segment.len() {
            for ((l, r), &frame) in left.iter_mut().zip(right).zip(&self.dry[segment]) {
                [*l, *r] = frame;
            }
        } else if dry > 0 {
            for (i, (l, r)) in segment.zip(left.iter_mut().zip(right)) {
                if self.bypassed[i] {
                    [*l, *r] = self.dry[i];
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_reset_needs_a_successful_reset_before_restart() {
        let unit = &airwindows_validation::fixtures::INTERRUPTED_RESET;
        let mut engine = Engine::new(unit);
        assert!(!engine.ready());
        assert!(engine.activate(unit));
        assert!(engine.ready());
        assert!(!engine.stop());
        assert!(!engine.ready());
        assert!(engine.stop());
        assert!(engine.ready());
        engine.deactivate();
        assert!(!engine.ready());
    }

    #[test]
    fn reactivation_starts_with_a_fresh_instance_and_preserves_parameters() {
        let desc = &airwindows_validation::fixtures::DELAY;
        let state = State::new(desc);
        state.set(0, 0.875);
        let mut engine = Engine::new(desc);
        assert!(engine.setup(48_000.0, 4, desc.latency_at(48_000.0), Precision::Double));
        let mut render = || {
            assert!(!engine.render(&state, 0..4, 4));
            assert!(engine.activate(desc));
            engine.left.copy_from_slice(&[0.75, -0.5, 0.125, 0.2]);
            engine.right.fill(-0.75);
            assert!(engine.render(&state, 0..4, 4));
            engine.deactivate();
            engine.left.clone()
        };
        assert_eq!(render(), render());
        assert_eq!(state.get(0), 0.875);
    }

    #[test]
    fn setup_changes_wait_for_the_next_block_even_during_automation() {
        let desc = &airwindows_validation::fixtures::SETUP_DELAY;
        let state = State::new(desc);
        state.set(state.bypass_id(), 1.0);
        let mut engine = Engine::new(desc);
        assert!(engine.setup(
            48_000.0,
            128,
            desc.max_latency_at(48_000.0),
            Precision::Double,
        ));
        assert!(engine.activate(desc));
        engine.left.fill(0.75);
        engine.right.fill(-0.25);
        assert!(engine.render(&state, 0..53, 128));
        state.set(2, 0.0);
        assert!(engine.render(&state, 53..128, 128));
        assert_eq!(engine.left[..80], [0.0; 80]);
        assert_eq!(engine.left[80..], [0.75; 48]);
        engine.left.fill(0.25);
        assert!(engine.render(&state, 0..128, 128));
        assert_eq!(engine.left, [0.25; 128]);
        state.set(2, 1.0);
        assert!(engine.render(&state, 0..128, 128));
        assert_eq!(engine.left[..84], [0.0; 84]);
        assert_eq!(engine.left[84..], [0.25; 44]);
    }

    #[test]
    fn bypass_and_control_echoes_leave_the_wet_ramp_intact() {
        const FRAMES: usize = 128;
        let desc = &airwindows_validation::fixtures::RAMP;
        for precision in [Precision::Single, Precision::Double] {
            for bypass in [true, false] {
                let state = State::new(desc);
                let mut engine = Engine::new(desc);
                assert!(engine.setup(48_000.0, FRAMES, 0, precision));
                assert!(engine.activate(desc));
                let mut reference = (desc.create)();
                // Model the native host conversion on each side of the engine.
                let host_sample = |sample: f64| match precision {
                    Precision::Single => f64::from(sample as f32),
                    Precision::Double => sample,
                };
                let left = std::array::from_fn::<_, FRAMES, _>(|i| {
                    host_sample((i as f64 * 0.17).sin() * 0.5)
                });
                let right = left.map(|x| -x * 0.25);
                for block in 0..3 {
                    if block == 1 {
                        state.set(1, 0.9);
                    }
                    let params = std::array::from_fn::<_, 3, _>(|id| state.get(id as u32));
                    let mut expected_l = left;
                    let mut expected_r = right;
                    match precision {
                        Precision::Single => reference.process_f32(
                            48_000.0,
                            &params,
                            &mut expected_l,
                            &mut expected_r,
                        ),
                        Precision::Double => {
                            reference.process(48_000.0, &params, &mut expected_l, &mut expected_r);
                        }
                    }
                    engine.left.copy_from_slice(&left);
                    engine.right.copy_from_slice(&right);
                    if block == 1 {
                        assert!(engine.render(&state, 0..31, FRAMES));
                        if bypass {
                            state.set(state.bypass_id(), 1.0);
                            expected_l[31..97].copy_from_slice(&left[31..97]);
                            expected_r[31..97].copy_from_slice(&right[31..97]);
                        } else {
                            // Two writes at one offset leave the original value.
                            state.set(1, 0.25);
                            state.set(1, 0.9);
                        }
                        assert!(engine.render(&state, 31..97, FRAMES));
                        state.set(state.bypass_id(), 0.0);
                        assert!(engine.render(&state, 97..FRAMES, FRAMES));
                    } else {
                        assert!(engine.render(&state, 0..FRAMES, FRAMES));
                    }
                    for i in 0..FRAMES {
                        assert_eq!(
                            [engine.left[i], engine.right[i]].map(host_sample),
                            [expected_l[i], expected_r[i]],
                            "{precision:?} block {block} frame {i}, bypass={bypass}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn wet_splits_offer_one_scan_of_the_clean_callback() {
        use airwindows_dsp::{Kernel, Metadata, Parameter};

        #[derive(Default)]
        struct Probe(u32);

        impl Kernel<1> for Probe {
            fn scan_block(&mut self, input: &mut dyn ExactSizeIterator<Item = [f64; 2]>) {
                assert_eq!(input.len(), 4);
                assert!(input.eq([[0.25, -0.125], [0.; 2], [0.; 2], [0.5, -0.75]]));
                self.0 += 1;
            }

            fn render(
                &mut self,
                _: airwindows_dsp::Precision,
                _: f64,
                _: &[f32; 1],
                left: &mut [f64],
                _: &mut [f64],
            ) {
                left.fill(f64::from(self.0));
            }
        }

        const PROBE: Descriptor = Descriptor::stereo::<Probe, _>(Metadata::stereo(
            "Scan",
            &[Parameter::new("Gain", 0.5)],
        ));
        for precision in [Precision::Single, Precision::Double] {
            let state = State::new(&PROBE);
            let mut engine = Engine::new(&PROBE);
            assert!(engine.setup(48_000., 5, 0, precision));
            assert!(engine.activate(&PROBE));
            // The fifth sample belongs to a longer callback. Audio::read
            // already cleans floats, but doubles reach DSP entry unchanged.
            engine.left.copy_from_slice(&[0.25, 0., 0., 0.5, 9.]);
            engine.right.copy_from_slice(&[-0.125, 0., 0., -0.75, 9.]);
            if precision == Precision::Double {
                engine.right[1] = f64::INFINITY;
                engine.right[2] = f64::from_bits(1);
                engine.left[2] = f64::MAX;
            }
            let activity = allocation_counter::measure(|| {
                assert!(engine.render(&state, 0..1, 4));
                state.set(state.bypass_id(), 1.);
                assert!(engine.render(&state, 1..2, 4));
                state.set(state.bypass_id(), 0.);
                state.set(0, 0.25);
                assert!(engine.render(&state, 2..3, 4));
                state.set(0, 0.75);
                assert!(engine.render(&state, 3..4, 4));
            });
            assert_eq!(activity, allocation_counter::AllocationInfo::default());
            assert_eq!(engine.left, [1., 0., 1., 1., 9.]);
        }
    }

    #[test]
    fn real_control_change_inside_bypass_reaches_wet_history_at_its_offset() {
        let desc = &airwindows_validation::fixtures::RAMP;
        let state = State::new(desc);
        let mut engine = Engine::new(desc);
        for precision in [Precision::Single, Precision::Double] {
            assert!(engine.setup(48_000.0, 32, 0, precision));
            assert!(engine.activate(desc));
            let mut reference = (desc.create)();
            state.set(1, 0.5);
            let mut params = std::array::from_fn::<_, 3, _>(|id| state.get(id as u32));
            let mut render = |params: &[f32], left: &mut [f64], right: &mut [f64]| match precision {
                Precision::Double => reference.process(48_000., params, left, right),
                Precision::Single => reference.process_widened_f32(48_000., params, left, right),
            };
            let mut left = [0.25; 32];
            let mut right = [-0.5; 32];
            engine.left.copy_from_slice(&left);
            engine.right.copy_from_slice(&right);
            render(&params, &mut left[..12], &mut right[..12]);
            params[1] = 0.9;
            render(&params, &mut left[12..], &mut right[12..]);
            for dry in [5..16, 20..23] {
                left[dry.clone()].fill(0.25);
                right[dry].fill(-0.5);
            }
            let activity = allocation_counter::measure(|| {
                for (start, end, bypass) in [
                    (0, 5, 0.),
                    (5, 12, 1.),
                    (12, 16, 1.),
                    (16, 20, 0.),
                    (20, 23, 1.),
                    (23, 32, 0.),
                ] {
                    if start == 12 {
                        state.set(1, 0.9);
                    }
                    state.set(state.bypass_id(), bypass);
                    assert!(engine.render(&state, start..end, 32));
                }
                assert_eq!(engine.left, left);
                assert_eq!(engine.right, right);
                // No dry selections may leak into the following wet block.
                engine.left.fill(0.25);
                engine.right.fill(-0.5);
                assert!(engine.render(&state, 0..32, 32));
                assert!(engine.stop());
            });
            assert_eq!(activity, allocation_counter::AllocationInfo::default());
            left.fill(0.25);
            right.fill(-0.5);
            render(&params, &mut left, &mut right);
            assert_eq!(engine.left, left);
            assert_eq!(engine.right, right);
            engine.deactivate();
        }
    }

    #[test]
    fn switching_bypass_mid_block_keeps_both_histories_current() {
        let desc = &airwindows_validation::fixtures::DELAY;
        let state = State::new(desc);
        let bypass = state.bypass_id();
        for precision in [Precision::Single, Precision::Double] {
            let input = [0.5, -0.25, 0.75, 0.625, -0.125, 0.5, -0.5, 0.25];
            let mut engine = Engine::new(desc);
            assert!(engine.setup(48_000.0, input.len(), desc.latency_at(48_000.0), precision));
            assert!(engine.activate(desc));
            engine.left.copy_from_slice(&input);
            let inverted = input.map(|x| -x);
            engine.right.copy_from_slice(&inverted);
            assert!(engine.render(&state, 0..3, 8));
            state.set(bypass, 1.0);
            assert!(engine.render(&state, 3..6, 8));
            state.set(bypass, 0.0);
            assert!(engine.render(&state, 6..8, 8));
            assert_eq!(engine.left[3..6], input[1..4]);
            assert_eq!(engine.right[3..6], inverted[1..4]);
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
        let desc = &airwindows_validation::fixtures::LONG_DELAY;
        let state = State::new(desc);
        state.set(state.bypass_id(), 1.0);
        let mut engine = Engine::new(desc);
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let latency = desc.latency_at(rate);
            assert!(engine.setup(rate, BLOCK, latency, Precision::Double));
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
                    assert!(engine.render(&state, 0..BLOCK, BLOCK));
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
            engine.deactivate();
        }
    }
}
