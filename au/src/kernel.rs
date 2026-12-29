//! Processing and latency-compensated bypass. No host pointers enter this module.
#![forbid(unsafe_code)]

use crate::{BUSY, Status};
use airwindows_dsp::{
    Descriptor, Effect,
    bypass::DryDelay,
    presets::{ActivePreset, PresetSlots, PresetWriter, Revision},
};
use atomic_refcell::{AtomicRefCell, AtomicRefMut};
use objc2_audio_toolbox::{
    kAudioUnitErr_FailedInitialization, kAudioUnitErr_InvalidParameterValue,
};
use std::sync::atomic::{
    AtomicBool, AtomicU32,
    Ordering::{Acquire, Relaxed, Release},
};

pub(super) const MAX_CHANGES: usize = 2_048;
const _: () = assert!(MAX_CHANGES <= u16::MAX as usize);

#[derive(Debug)]
struct Change {
    id: u32,
    offset: u32,
    value: f32,
    scheduled: bool,
    host_order: u16,
}

// Preserve the host's u32 fields. A full queue fits in 32 KiB.
const _: () = assert!(size_of::<Change>() <= 16);

/// The queue is in submission order, even after a cached pull has removed
/// some events. Preserve ties without allocating a stable sort's scratch space.
fn order_changes(changes: &mut [Change]) {
    if !changes.is_sorted_by_key(|c| c.offset) {
        for (index, change) in changes.iter_mut().enumerate() {
            change.host_order = index as u16;
        }
        changes.sort_unstable_by_key(|c| (c.offset, c.host_order));
    }
}

#[derive(Debug)]
pub(super) struct Controls {
    pending: AtomicRefCell<Pending>,
    render_frames: AtomicU32,
    banks: PresetSlots<Bank>,
    writer: AtomicRefCell<PresetWriter>,
}

#[derive(Debug)]
struct Pending {
    active: ActivePreset,
    changes: Vec<Change>,
}

#[derive(Debug)]
pub(super) struct Bank {
    pub(super) revision: Revision,
    scheduled_at_zero: Box<[AtomicBool]>,
    pub(super) params: Box<[AtomicU32]>,
    pub(super) bypass: AtomicBool,
}

// Real slices are at most 1,048,576 frames. Use a single atomic to
// publish both the end of a pull and whether its schedule was consumed.
const OUTSIDE_RENDER: u32 = u32::MAX;
const EXPIRED: u32 = u32::MAX - 1;

impl Controls {
    /// The kernel's exclusive borrow allows only one render at a time.
    pub(super) fn render_scope(&self, frames: u32) -> Result<impl Drop + '_, i32> {
        struct Render<'a>(&'a Controls);
        impl Drop for Render<'_> {
            fn drop(&mut self) {
                // A successful render closed its schedule before releasing
                // the queue. A skipped render still has events to retire.
                if self.0.render_frames.load(Relaxed) != OUTSIDE_RENDER {
                    self.0.render_frames.store(EXPIRED, Release);
                }
            }
        }

        // Resolve a skipped pull before publishing a new frame count.
        if self.render_frames.load(Acquire) == EXPIRED {
            drop(self.pending()?);
        }
        // Scope starts before frame-count validation. Even an oversized
        // request must retire its own schedule on the way out.
        self.render_frames.store(frames.min(EXPIRED - 1), Relaxed);
        Ok(Render(self))
    }

    pub(super) fn schedule_limit(&self, max_frames: u32) -> u32 {
        max_frames.min(self.render_frames.load(Relaxed))
    }

    pub(super) fn current(&self) -> &Bank {
        self.banks.latest()
    }

    // Only the holder of the queue advances its cursor. Recall publishes
    // into a separate bank even between input validation and the final pull.
    fn pending(&self) -> Result<(AtomicRefMut<'_, Pending>, &Bank), i32> {
        let mut pending = self.pending.try_borrow_mut().map_err(|_| BUSY)?;
        let (bank, replaced) = self.banks.acquire(&mut pending.active);
        if replaced {
            pending.changes.clear();
        }
        if self.render_frames.load(Acquire) == EXPIRED {
            pending.changes.retain(|change| !change.scheduled);
            self.render_frames.store(OUTSIDE_RENDER, Release);
        }
        Ok((pending, bank))
    }

    fn for_block(&self, frames: usize) -> Result<(AtomicRefMut<'_, Pending>, &Bank), i32> {
        let (mut pending, bank) = self.pending()?;
        if pending.changes.iter().any(|e| e.offset as usize >= frames) {
            // Reject this schedule together. Separate SetParameter calls
            // still belong to the retry when their offsets fit.
            pending
                .changes
                .retain(|e| !e.scheduled && (e.offset as usize) < frames);
            return Err(kAudioUnitErr_InvalidParameterValue);
        }
        Ok((pending, bank))
    }

    pub(super) fn set_bypass(&self, bypass: bool) -> Result<bool, i32> {
        let (_pending, bank) = self.pending()?;
        Ok(bank.bypass.swap(bypass, Relaxed) != bypass)
    }

    pub(super) fn queue(&self, id: u32, offset: u32, value: f32) -> Status {
        self.enqueue(std::iter::once((id, offset, value)), false)
    }

    pub(super) fn schedule(
        &self,
        changes: impl ExactSizeIterator<Item = (u32, u32, f32)> + Clone,
    ) -> Status {
        self.enqueue(changes, true)
    }

    /// Accept an already validated batch or reject it in full.
    fn enqueue(
        &self,
        changes: impl ExactSizeIterator<Item = (u32, u32, f32)> + Clone,
        scheduled: bool,
    ) -> Status {
        let (mut queue, bank) = self.pending()?;
        let pending = &mut queue.changes;
        // During pre-render even frame zero belongs to this pull. Outside
        // a render the host can read back immediate changes right away.
        let defer = scheduled && self.render_frames.load(Relaxed) != OUTSIDE_RENDER;
        let free = pending.capacity() - pending.len();
        let needed = if !defer && changes.len() > free {
            changes
                .clone()
                .filter(|&(_, offset, _)| offset != 0)
                .count()
        } else {
            changes.len()
        };
        if needed > free {
            return Err(BUSY);
        }
        bank.revision.publish(|| {
            for (id, offset, value) in changes {
                if offset == 0 && !defer {
                    bank.params[id as usize].store(value.to_bits(), Relaxed);
                    bank.scheduled_at_zero[id as usize].store(false, Relaxed);
                } else {
                    if offset == 0 {
                        bank.scheduled_at_zero[id as usize].store(true, Relaxed);
                    }
                    // Append in constant time. Inserting each event by offset
                    // makes a reversed batch move the entire queue repeatedly.
                    pending.push(Change {
                        id,
                        offset,
                        value,
                        scheduled,
                        host_order: 0,
                    });
                }
            }
        });
        Ok(())
    }

    pub(super) fn reset(&self) -> Status {
        self.pending
            .try_borrow_mut()
            .map_err(|_| BUSY)?
            .changes
            .clear();
        Ok(())
    }

    /// The host can recall while an upstream callback is producing audio.
    /// Publishing cannot contend with either borrow of the event queue.
    pub(super) fn restore(&self, values: impl Iterator<Item = f32>, bypass: bool) -> Status {
        let mut writer = self.writer.try_borrow_mut().map_err(|_| BUSY)?;
        self.banks.publish(&mut writer, |spare| {
            for (value, param) in values.zip(&spare.params) {
                param.store(value.to_bits(), Relaxed);
            }
            spare.bypass.store(bypass, Relaxed);
            Ok(())
        })
    }

    pub(super) fn new(desc: &Descriptor) -> Self {
        Self {
            pending: AtomicRefCell::new(Pending {
                active: ActivePreset::default(),
                changes: Vec::with_capacity(if desc.params.is_empty() {
                    0
                } else {
                    MAX_CHANGES
                }),
            }),
            render_frames: AtomicU32::new(OUTSIDE_RENDER),
            banks: PresetSlots::new(|| Bank {
                revision: Revision::default(),
                scheduled_at_zero: desc.params.iter().map(|_| AtomicBool::new(false)).collect(),
                params: desc
                    .params
                    .iter()
                    .map(|param| AtomicU32::new(param.default.to_bits()))
                    .collect(),
                bypass: AtomicBool::new(false),
            }),
            writer: AtomicRefCell::default(),
        }
    }
}

pub(super) struct Kernel {
    desc: &'static Descriptor,
    effect: Box<dyn Effect>,
    failed: bool,
    params: Box<[f32]>,
    next_params: Box<[f32]>,
    delay: DryDelay,
    pub(super) audio: [Box<[f64]>; 2],
    pub(super) input: [Box<[f32]>; 2],
    pub(super) output: [Box<[f32]>; 2],
    pub(super) last_render: Option<airwindows_au_core::RenderKey>,
}

impl Kernel {
    #[cfg(test)]
    pub(super) fn new(desc: &'static Descriptor, frames: usize, rate: f64) -> Self {
        Self::allocate(desc, frames, rate, [true; 2])
    }

    #[cfg(test)]
    pub(super) fn allocate(
        desc: &'static Descriptor,
        frames: usize,
        rate: f64,
        allocate: [bool; 2],
    ) -> Self {
        Self::with_feed(None, desc, frames, rate, allocate)
    }

    pub(super) fn with_feed(
        feed: Option<&std::sync::Arc<airwindows_panel::Feed>>,
        desc: &'static Descriptor,
        frames: usize,
        rate: f64,
        allocate: [bool; 2],
    ) -> Self {
        let channel_frames = |ch| if desc.mono && ch == 1 { 0 } else { frames };
        Self {
            desc,
            effect: airwindows_panel::Feed::observe(feed, (desc.activate)(rate)),
            failed: false,
            params: vec![0.0; desc.params.len()].into_boxed_slice(),
            next_params: vec![0.0; desc.params.len()].into_boxed_slice(),
            delay: DryDelay::new(desc.max_latency_at(rate)),
            // DryDelay and the processor boundary take equal-length slices.
            // In a mono AU the second scratch channel stays silent.
            audio: std::array::from_fn(|_| vec![0.0; frames].into_boxed_slice()),
            // Share this pair between the source pull and AU-owned output.
            input: std::array::from_fn(|ch| {
                let count = if allocate.contains(&true) {
                    channel_frames(ch)
                } else {
                    0
                };
                vec![0.0; count].into_boxed_slice()
            }),
            output: std::array::from_fn(|ch| vec![0.0; channel_frames(ch)].into_boxed_slice()),
            last_render: None,
        }
    }

    /// AU reset preserves host parameters and all preallocated storage.
    pub(super) fn reset(&mut self) {
        self.last_render = None;
        // A reset can unwind after changing only part of the effect.
        self.failed = true;
        self.effect.reset();
        self.delay.reset();
        self.failed = false;
    }

    pub(super) fn check_pull(&self, controls: &Controls, frames: usize) -> Status {
        if self.failed {
            return Err(kAudioUnitErr_FailedInitialization);
        }
        // Release the queue before calling the source. The callback can
        // submit more events, so process checks the final batch as well.
        if frames != 0 {
            drop(controls.for_block(frames)?);
        }
        Ok(())
    }

    pub(super) fn process(&mut self, controls: &Controls, rate: f64, frames: usize) -> Status {
        if self.failed {
            return Err(kAudioUnitErr_FailedInitialization);
        }
        if frames == 0 {
            return Ok(());
        }
        let (mut pending, bank) = controls.for_block(frames)?;
        // A rejected pull leaves the last output intact. Invalidate its
        // timestamp only when processing may overwrite that output.
        self.last_render = None;
        order_changes(&mut pending.changes);
        let [a, b] = &mut self.audio;
        let (left, right) = (&mut a[..frames], &mut b[..frames]);
        // Snapshot bypass with the controls. A preset arriving while the
        // processor runs is applied to the next block as a whole.
        for (param, value) in self.params.iter_mut().zip(&bank.params) {
            *param = f32::from_bits(value.load(Relaxed));
        }
        let bypass = bank.bypass.load(Relaxed);
        // Fixed and rate-dependent delays are final at initialization.
        // Only a setup control can change the delay of a live unit.
        if self.desc.setup_parameter().is_some() {
            self.delay
                .set_latency(self.desc.configured_latency(rate, |i| self.params[i]));
        }
        if bypass {
            let [dry_l, dry_r] = &mut self.output;
            self.delay.capture(left, right, |i, [l, r]| {
                dry_l[i] = l as f32;
                if !self.desc.mono {
                    dry_r[i] = r as f32;
                }
            });
        } else {
            self.delay.advance(left, right);
        }
        // Keep the effect state current even when bypassed.
        // Retire partial state until reset if a processor panics. The outer
        // AU entry point converts the unwind to a failed render.
        self.failed = true;
        let mut start = 0;
        // Several effects smooth a change over exactly one process call.
        // A redundant event must not shorten that ramp. Coalesce each offset
        // before splitting, using only the last write to each touched control.
        for group in pending.changes.chunk_by(|a, b| a.offset == b.offset) {
            let offset = group[0].offset as usize;
            for change in group {
                let id = change.id as usize;
                self.next_params[id] = if offset == 0 && !bank.scheduled_at_zero[id].load(Relaxed) {
                    self.params[id]
                } else {
                    change.value
                };
            }
            if group
                .iter()
                .all(|c| self.params[c.id as usize] == self.next_params[c.id as usize])
            {
                continue;
            }
            if start < offset {
                if start == 0 {
                    // Meltdown needs the entire pull before the first edit
                    // splits the already sanitized, in-place audio.
                    let mut input = left.iter().zip(&*right).map(|(&l, &r)| [l, r]);
                    self.effect.scan_block(&mut input);
                }
                self.effect.set_block_tail(frames - offset);
                self.effect.process_widened_f32(
                    rate,
                    &self.params,
                    &mut left[start..offset],
                    &mut right[start..offset],
                );
                start = offset;
            }
            for change in group {
                let id = change.id as usize;
                if self.next_params[id] != self.params[id] {
                    self.params[id] = self.next_params[id];
                }
            }
        }
        if !pending.changes.is_empty() {
            bank.revision.publish(|| {
                for (param, &value) in bank.params.iter().zip(&self.params) {
                    param.store(value.to_bits(), Relaxed);
                }
            });
            pending.changes.clear();
        }
        // All boundaries have been consumed. A host may now submit changes
        // for the next pull while the last DSP segment runs.
        controls.render_frames.store(OUTSIDE_RENDER, Release);
        drop(pending);
        self.effect.process_widened_f32(
            rate,
            &self.params,
            &mut left[start..],
            &mut right[start..],
        );
        self.failed = false;
        if !bypass {
            for (out, input) in self.output.iter_mut().zip(&self.audio) {
                for (out, &sample) in out.iter_mut().zip(&input[..frames]) {
                    let sample = sample as f32;
                    *out = if sample.is_normal() { sample } else { 0.0 };
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_unit_processes_each_frame_once_and_keeps_the_dry_delay_aligned() -> Status {
        use airwindows_dsp::{Metadata, MonoKernel, Parameter, Precision};
        use std::cell::Cell;
        thread_local! {
            static PROCESSED: Cell<usize> = const { Cell::new(0) };
        }
        #[derive(Default)]
        struct Delay(f64);
        impl MonoKernel<1> for Delay {
            fn render_mono(
                &mut self,
                _: Precision,
                _: f64,
                [gain]: &[f32; 1],
                samples: &mut [f64],
            ) {
                PROCESSED.set(PROCESSED.get() + samples.len());
                for sample in samples {
                    *sample = std::mem::replace(&mut self.0, *sample) * f64::from(*gain);
                }
            }
        }
        const UNIT: Descriptor = Descriptor::mono_unit::<Delay, _>(
            Metadata::mono("Test", &[Parameter::new("Gain", 1.0)]).with_latency(1),
        );
        let controls = Controls::new(&UNIT);
        let mut kernel = Kernel::new(&UNIT, 8, 48_000.0);
        assert!(kernel.input[1].is_empty() && kernel.output[1].is_empty());
        kernel.audio[0][..4].copy_from_slice(&[0.25, 0.5, 0.75, 1.0]);
        controls.queue(0, 2, 0.5)?;
        PROCESSED.set(0);
        let activity = allocation_counter::measure(|| {
            kernel.process(&controls, 48_000.0, 4).unwrap();
            assert_eq!(kernel.output[0][..4], [0.0, 0.25, 0.25, 0.375]);
            controls.current().bypass.store(true, Relaxed);
            kernel.audio[0][..2].copy_from_slice(&[-0.25, 0.5]);
            kernel.process(&controls, 48_000.0, 2).unwrap();
            assert_eq!(kernel.output[0][..2], [1.0, -0.25]);
            kernel.reset();
            kernel.process(&controls, 48_000.0, 1).unwrap();
            assert_eq!(kernel.output[0][0], 0.0);
        });
        assert_eq!(activity, allocation_counter::AllocationInfo::default());
        assert_eq!(PROCESSED.get(), 7);
        Ok(())
    }

    fn delayed() -> (Controls, Kernel) {
        let desc = &airwindows_validation::fixtures::DELAY;
        (Controls::new(desc), Kernel::new(desc, 8, 48_000.0))
    }

    #[test]
    fn scheduled_edits_share_one_stereo_scan_even_in_bypass() -> Status {
        use airwindows_dsp::{Metadata, Parameter, Precision};
        #[derive(Default)]
        struct Lookahead(Option<[f64; 2]>);
        impl airwindows_dsp::Kernel<1> for Lookahead {
            fn scan_block(&mut self, input: &mut dyn ExactSizeIterator<Item = [f64; 2]>) {
                assert!(self.0.is_none());
                assert_eq!(input.len(), 4);
                self.0 = input.last();
            }
            fn render(
                &mut self,
                _: Precision,
                _: f64,
                &[gain]: &[f32; 1],
                left: &mut [f64],
                right: &mut [f64],
            ) {
                let [l, r] = self.0.expect("scan before the first segment");
                left.fill(l * f64::from(gain));
                right.fill(r * f64::from(gain));
            }
        }
        const UNIT: Descriptor = Descriptor::stereo::<Lookahead, _>(Metadata::stereo(
            "Test",
            &[Parameter::new("Gain", 1.)],
        ));
        for bypass in [false, true] {
            let controls = Controls::new(&UNIT);
            let mut kernel = Kernel::new(&UNIT, 8, 48_000.);
            kernel.audio[0][3] = 2.;
            kernel.audio[1][3] = -1.;
            controls.set_bypass(bypass)?;
            controls.schedule([(0, 3, 0.25), (0, 1, 1.), (0, 2, 0.5)].into_iter())?;
            let stats =
                allocation_counter::measure(|| kernel.process(&controls, 48_000., 4).unwrap());
            assert_eq!(stats, allocation_counter::AllocationInfo::default());
            assert_eq!(kernel.audio[0][..4], [2., 2., 1., 0.5]);
            assert_eq!(kernel.audio[1][..4], [-1., -1., -0.5, -0.25]);
            assert_eq!(kernel.output[0][0], if bypass { 0. } else { 2. });
        }
        Ok(())
    }

    #[test]
    fn wet_to_bypass_keeps_prior_dry_samples_and_reset_clears_them() -> Status {
        let (controls, mut kernel) = delayed();
        kernel.audio[0][..3].copy_from_slice(&[0.0, -0.25, 0.75]);
        kernel.process(&controls, 48_000.0, 3)?;
        controls.current().bypass.store(true, Relaxed);
        kernel.audio[0].fill(0.0);
        kernel.process(&controls, 48_000.0, 2)?;
        assert_eq!(kernel.output[0][..2], [-0.25, 0.75]);

        kernel.audio[0][0] = 1.0;
        kernel.process(&controls, 48_000.0, 1)?;
        kernel.reset();
        kernel.audio[0].fill(0.0);
        kernel.process(&controls, 48_000.0, 3)?;
        assert_eq!(kernel.output[0][..3], [0.0; 3]);
        Ok(())
    }

    #[test]
    fn preset_restore_does_not_block_a_pull_and_retires_earlier_edits() -> Status {
        let (controls, mut kernel) = delayed();
        controls.queue(0, 1, 0.25)?;
        let values = std::iter::once(0.75).inspect(|_| {
            kernel.check_pull(&controls, 8).unwrap();
            kernel.process(&controls, 48_000.0, 8).unwrap();
            assert_eq!(*kernel.params, [0.25]);
            controls.queue(0, 1, 0.125).unwrap();
        });
        controls.restore(values, true)?;
        kernel.process(&controls, 48_000.0, 8)?;
        assert_eq!(*kernel.params, [0.75]);
        assert!(controls.current().bypass.load(Relaxed));
        Ok(())
    }

    #[test]
    fn redundant_automation_does_not_shorten_a_gain_ramp() -> Status {
        let desc = &airwindows_validation::fixtures::RAMP;
        let render = |events: &[(u32, u32, f32)]| -> Result<_, i32> {
            let controls = Controls::new(desc);
            let mut kernel = Kernel::new(desc, 32, 48_000.0);
            for gain in [0.25, 0.75] {
                controls.queue(1, 0, gain)?;
                if gain == 0.75 {
                    controls.schedule(events.iter().copied())?;
                }
                kernel.audio[0].fill(0.25);
                kernel.audio[1].fill(-0.25);
                kernel.process(&controls, 48_000.0, 32)?;
            }
            Ok(kernel.output)
        };
        let expected = render(&[])?;
        assert_eq!(render(&[(1, 12, 0.75)])?, expected);
        // Only the last write to a control at a given frame takes effect.
        assert_eq!(
            render(&[(1, 12, 0.0), (2, 12, 0.5), (1, 12, 0.75)])?,
            expected
        );
        assert_eq!(
            render(&[(1, 12, 0.0), (2, 12, 0.75), (1, 12, 0.75)])?,
            render(&[(2, 12, 0.75)])?
        );
        assert_ne!(render(&[(2, 12, 0.75)])?, expected);
        Ok(())
    }

    #[test]
    fn a_rejected_short_pull_keeps_independent_valid_edits() -> Status {
        let (controls, mut kernel) = delayed();
        controls.queue(0, 1, 0.25)?;
        controls.queue(0, 8, 0.75)?;
        assert_eq!(
            kernel.process(&controls, 48_000.0, 8),
            Err(kAudioUnitErr_InvalidParameterValue)
        );
        kernel.process(&controls, 48_000.0, 8)?;
        assert_eq!(*kernel.params, [0.25]);
        controls.queue(0, 2, 0.25)?;
        controls.queue(0, 2, 0.75)?;
        kernel.process(&controls, 48_000.0, 8)?;
        assert_eq!(*kernel.params, [0.75]);
        Ok(())
    }

    #[test]
    fn a_schedule_after_the_last_boundary_belongs_to_the_next_pull() -> Status {
        let (controls, mut kernel) = delayed();
        let scope = controls.render_scope(8)?;
        kernel.process(&controls, 48_000., 8)?;
        controls.schedule([(0, 0, 0.75), (0, 3, 0.25)].into_iter())?;
        drop(scope);
        assert_eq!(
            f32::from_bits(controls.current().params[0].load(Relaxed)),
            0.75
        );
        let _next = controls.render_scope(8)?;
        kernel.process(&controls, 48_000., 8)?;
        assert_eq!(*kernel.params, [0.25]);
        Ok(())
    }

    #[test]
    fn a_skipped_render_retires_only_its_own_scheduled_events() -> Status {
        let (controls, mut kernel) = delayed();
        controls.queue(0, 1, 0.25)?;
        {
            let _scope = controls.render_scope(8)?;
            controls.schedule([(0, 0, 0.125), (0, 7, 1.)].into_iter())?;
        }
        // A conflicting submission cannot make the expired batch current.
        let locked = controls.pending.borrow_mut();
        assert!(matches!(controls.render_scope(4), Err(BUSY)));
        drop(locked);
        {
            let _scope = controls.render_scope(4)?;
            kernel.process(&controls, 48_000., 4)?;
        }
        assert_eq!(*kernel.params, [0.25]);
        // An out-of-render submission can retire the old batch instead.
        drop(controls.render_scope(8)?);
        controls.schedule([(0, 0, 0.375), (0, 2, 0.75)].into_iter())?;
        assert_eq!(
            f32::from_bits(controls.current().params[0].load(Relaxed)),
            0.375
        );
        let _scope = controls.render_scope(4)?;
        kernel.process(&controls, 48_000., 4)?;
        assert_eq!(*kernel.params, [0.75]);
        Ok(())
    }

    #[test]
    fn only_deferred_changes_consume_capacity() -> Status {
        let (controls, _) = delayed();
        let value = || f32::from_bits(controls.current().params[0].load(Relaxed));
        controls.schedule(std::iter::repeat_n((0, 1, 0.5), MAX_CHANGES - 1))?;
        let batch = [(0, 0, 0.25), (0, 1, 0.75)];
        assert_eq!(controls.schedule(batch.into_iter()), Ok(()));
        assert_eq!(value(), 0.25);
        controls.queue(0, 0, 0.5)?;
        assert_eq!(controls.schedule(batch.into_iter()), Err(BUSY));
        assert_eq!(value(), 0.5);
        let _render = controls.render_scope(8)?;
        assert_eq!(controls.schedule(std::iter::once(batch[0])), Err(BUSY));
        assert_eq!(controls.pending()?.0.changes.len(), MAX_CHANGES);
        Ok(())
    }

    #[test]
    fn full_reverse_batches_preserve_submission_order_at_every_offset() -> Status {
        let (controls, _) = delayed();
        let frames = MAX_CHANGES as u32 / 2;
        for value in [0.25, 0.75] {
            controls.schedule((0..frames).rev().map(|i| (0, i + 1, value)))?;
        }
        assert_eq!(controls.queue(0, 1, 0.5), Err(BUSY));
        let (mut pending, _) = controls.pending()?;
        order_changes(&mut pending.changes);
        assert_eq!(pending.changes.len(), MAX_CHANGES);
        for (i, pair) in pending.changes.as_chunks::<2>().0.iter().enumerate() {
            assert_eq!([pair[0].offset, pair[1].offset], [i as u32 + 1; 2]);
            assert_eq!([pair[0].value, pair[1].value], [0.25, 0.75]);
        }
        Ok(())
    }

    #[test]
    fn a_failed_reset_suspends_processing_until_reset_succeeds() -> Status {
        use airwindows_validation::fixtures::INTERRUPTED_RESET;
        let unit = crate::Plugin::new(&INTERRUPTED_RESET, u32::from_be_bytes(*b"tRST"));
        unit.initialize()?;
        assert_eq!(
            crate::reset(&unit, 0, 0),
            kAudioUnitErr_FailedInitialization
        );
        {
            let mut state = unit.kernel.borrow_mut();
            let kernel = state.as_mut().unwrap();
            assert_eq!(
                kernel.check_pull(&unit.controls, 8),
                Err(kAudioUnitErr_FailedInitialization)
            );
            assert_eq!(
                kernel.process(&unit.controls, 44_100., 8),
                Err(kAudioUnitErr_FailedInitialization)
            );
        }
        assert_eq!(crate::reset(&unit, 0, 0), 0);
        unit.kernel
            .borrow_mut()
            .as_mut()
            .unwrap()
            .process(&unit.controls, 44_100., 8)
    }

    #[test]
    fn rate_latency_is_computed_only_at_initialization() -> Status {
        use airwindows_validation::fixtures::DELAY;
        use std::cell::Cell;
        thread_local! {
            static CALLS: Cell<u32> = const { Cell::new(0) };
        }
        const UNIT: Descriptor = Descriptor {
            metadata: DELAY.metadata.with_rate_dependent_latency(
                |rate| {
                    CALLS.set(CALLS.get() + 1);
                    if rate > 48000. { 2 } else { 1 }
                },
                1,
            ),
            ..DELAY
        };
        CALLS.set(0);
        let controls = Controls::new(&UNIT);
        let mut kernel = Kernel::new(&UNIT, 8, 96000.);
        controls.current().bypass.store(true, Relaxed);
        for _ in 0..3 {
            kernel.reset();
            kernel.audio[0][..3].copy_from_slice(&[0.75, 0., 0.]);
            kernel.process(&controls, 96000., 3)?;
            assert_eq!(kernel.output[0][..3], [0., 0., 0.75]);
        }
        assert_eq!(CALLS.get(), 1);
        Ok(())
    }
}
