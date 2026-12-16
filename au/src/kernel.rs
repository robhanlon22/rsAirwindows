//! Processing and latency-compensated bypass. No host pointers enter this module.
#![forbid(unsafe_code)]

use crate::{BUSY, Status};
use airwindows_dsp::{Descriptor, Effect, bypass::DryDelay};
use atomic_refcell::{AtomicRefCell, AtomicRefMut};
use objc2_audio_toolbox::{
    kAudioUnitErr_FailedInitialization, kAudioUnitErr_InvalidParameterValue,
};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

pub(super) const MAX_CHANGES: usize = 2_048;
const _: () = assert!(MAX_CHANGES <= u16::MAX as usize);

#[derive(Debug)]
struct Change {
    id: usize,
    offset: usize,
    value: f32,
    scheduled: bool,
    host_order: u16,
}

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
    pending: AtomicRefCell<Vec<Change>>,
    render_frames: AtomicU32,
    expire_scheduled: AtomicBool,
    scheduled_at_zero: Box<[AtomicBool]>,
    pub(super) params: Box<[AtomicU32]>,
    pub(super) bypass: AtomicBool,
}

const OUTSIDE_RENDER: u32 = u32::MAX;

impl Controls {
    /// The kernel's exclusive borrow allows only one render at a time.
    pub(super) fn render_scope(&self, frames: u32) -> impl Drop + '_ {
        struct Render<'a>(&'a Controls);
        impl Drop for Render<'_> {
            fn drop(&mut self) {
                self.0.render_frames.store(OUTSIDE_RENDER, Relaxed);
                self.0.expire_scheduled.store(true, Relaxed);
            }
        }

        self.render_frames.store(frames, Relaxed);
        Render(self)
    }

    pub(super) fn schedule_limit(&self, max_frames: u32) -> u32 {
        max_frames.min(self.render_frames.load(Relaxed))
    }

    fn pending(&self) -> Result<AtomicRefMut<'_, Vec<Change>>, i32> {
        let mut pending = self.pending.try_borrow_mut().map_err(|_| BUSY)?;
        // A cached or failed pull can skip process(). Retire its schedule
        // on the next successful borrow, preserving direct SetParameter writes.
        if self.expire_scheduled.swap(false, Relaxed) {
            pending.retain(|change| !change.scheduled);
        }
        Ok(pending)
    }

    // The host can submit offsets up to the maximum slice size before it
    // decides how many frames to request. Reject an invalid batch as a unit.
    fn for_block(&self, frames: usize) -> Result<AtomicRefMut<'_, Vec<Change>>, i32> {
        let mut pending = self.pending()?;
        if pending.iter().any(|e| e.offset >= frames) {
            pending.clear();
            return Err(kAudioUnitErr_InvalidParameterValue);
        }
        Ok(pending)
    }

    /// A direct write supersedes earlier pre-render events at frame zero.
    /// Keep it visible to readers immediately, even on a cached pull.
    pub(super) fn immediate(&self, id: usize, value: f32) {
        self.params[id].store(value.to_bits(), Relaxed);
        self.scheduled_at_zero[id].store(false, Relaxed);
    }

    pub(super) fn queue(&self, id: usize, offset: usize, value: f32) -> Status {
        self.enqueue(std::iter::once((id, offset, value)), false)
    }

    pub(super) fn schedule(
        &self,
        changes: impl ExactSizeIterator<Item = (usize, usize, f32)> + Clone,
    ) -> Status {
        self.enqueue(changes, true)
    }

    /// Accept an already validated batch or reject it in full.
    fn enqueue(
        &self,
        changes: impl ExactSizeIterator<Item = (usize, usize, f32)> + Clone,
        scheduled: bool,
    ) -> Status {
        let mut pending = self.pending()?;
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
        for (id, offset, value) in changes {
            if offset == 0 && !defer {
                self.immediate(id, value);
            } else {
                if offset == 0 {
                    self.scheduled_at_zero[id].store(true, Relaxed);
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
        Ok(())
    }

    pub(super) fn reset(&self) -> Status {
        self.pending.try_borrow_mut().map_err(|_| BUSY)?.clear();
        Ok(())
    }

    /// Keep the render's parameter snapshot from interleaving with a preset.
    pub(super) fn restore(&self, values: impl Iterator<Item = f32>, bypass: bool) -> Status {
        let mut pending = self.pending.try_borrow_mut().map_err(|_| BUSY)?;
        pending.clear();
        for (value, param) in values.zip(&self.params) {
            param.store(value.to_bits(), Relaxed);
        }
        self.bypass.store(bypass, Relaxed);
        Ok(())
    }

    pub(super) fn new(desc: &Descriptor) -> Self {
        Self {
            pending: AtomicRefCell::new(Vec::with_capacity(if desc.params.is_empty() {
                0
            } else {
                MAX_CHANGES
            })),
            render_frames: AtomicU32::new(OUTSIDE_RENDER),
            expire_scheduled: AtomicBool::new(false),
            scheduled_at_zero: desc.params.iter().map(|_| AtomicBool::new(false)).collect(),
            params: desc
                .params
                .iter()
                .map(|param| AtomicU32::new(param.default.to_bits()))
                .collect(),
            bypass: AtomicBool::new(false),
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
    pub(super) last_render: Option<crate::render::RenderKey>,
}

impl Kernel {
    pub(super) fn new(desc: &'static Descriptor, frames: usize, rate: f64) -> Self {
        Self {
            desc,
            effect: (desc.create)(),
            failed: false,
            params: vec![0.0; desc.params.len()].into_boxed_slice(),
            next_params: vec![0.0; desc.params.len()].into_boxed_slice(),
            delay: DryDelay::new(desc.max_latency_at(rate)),
            audio: std::array::from_fn(|_| vec![0.0; frames].into_boxed_slice()),
            input: std::array::from_fn(|_| vec![0.0; frames].into_boxed_slice()),
            output: std::array::from_fn(|_| vec![0.0; frames].into_boxed_slice()),
            last_render: None,
        }
    }

    /// AU reset preserves host parameters and all preallocated storage.
    pub(super) fn reset(&mut self) {
        self.last_render = None;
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
        let mut pending = controls.for_block(frames)?;
        order_changes(&mut pending);
        let [a, b] = &mut self.audio;
        let (left, right) = (&mut a[..frames], &mut b[..frames]);
        // Snapshot bypass with the controls. A preset arriving while the
        // processor runs is applied to the next block as a whole.
        for (param, value) in self.params.iter_mut().zip(&controls.params) {
            *param = f32::from_bits(value.load(Relaxed));
        }
        let bypass = controls.bypass.load(Relaxed);
        // Setup parameters cannot be queued mid-block. The wet processor
        // and dry history must use the same configuration for this render.
        self.delay
            .set_latency(self.desc.configured_latency(rate, |i| self.params[i]));
        if bypass {
            let [dry_l, dry_r] = &mut self.output;
            self.delay.capture(left, right, |i, [l, r]| {
                dry_l[i] = l as f32;
                dry_r[i] = r as f32;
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
        for group in pending.chunk_by(|a, b| a.offset == b.offset) {
            let offset = group[0].offset;
            for change in group {
                let id = change.id;
                self.next_params[id] =
                    if offset == 0 && !controls.scheduled_at_zero[id].load(Relaxed) {
                        self.params[id]
                    } else {
                        change.value
                    };
            }
            if group
                .iter()
                .all(|c| self.params[c.id] == self.next_params[c.id])
            {
                continue;
            }
            if start < offset {
                self.effect.process_f32(
                    rate,
                    &self.params,
                    &mut left[start..offset],
                    &mut right[start..offset],
                );
                start = offset;
            }
            for change in group {
                let id = change.id;
                if self.next_params[id] != self.params[id] {
                    self.params[id] = self.next_params[id];
                    controls.params[id].store(self.params[id].to_bits(), Relaxed);
                }
            }
        }
        pending.clear();
        // Release the automation queue before processing the rest of the
        // block. A host restoring state can then clear it during rendering.
        drop(pending);
        self.effect
            .process_f32(rate, &self.params, &mut left[start..], &mut right[start..]);
        self.failed = false;
        if !bypass {
            for (out, input) in self.output.iter_mut().zip(&self.audio) {
                for (out, &sample) in out[..frames].iter_mut().zip(input) {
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

    fn delayed() -> (Controls, Kernel) {
        let desc = &airwindows_validation::fixtures::DELAY;
        (Controls::new(desc), Kernel::new(desc, 8, 48_000.0))
    }

    #[test]
    fn wet_to_bypass_keeps_prior_dry_samples_and_reset_clears_them() -> Status {
        let (controls, mut kernel) = delayed();
        kernel.audio[0][..3].copy_from_slice(&[0.0, -0.25, 0.75]);
        kernel.process(&controls, 48_000.0, 3)?;
        controls.bypass.store(true, Relaxed);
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
    fn preset_restore_excludes_render_and_clears_pending_automation() -> Status {
        let (controls, mut kernel) = delayed();
        controls.queue(0, 1, 0.25)?;
        let values = std::iter::once(0.75).inspect(|_| {
            assert_eq!(kernel.process(&controls, 48_000.0, 8), Err(BUSY));
        });
        controls.restore(values, true)?;
        kernel.process(&controls, 48_000.0, 8)?;
        assert_eq!(*kernel.params, [0.75]);
        assert!(controls.bypass.load(Relaxed));
        Ok(())
    }

    #[test]
    fn redundant_automation_does_not_shorten_a_gain_ramp() -> Status {
        let desc = &airwindows_validation::fixtures::RAMP;
        let render = |events: &[(usize, usize, f32)]| -> Result<_, i32> {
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
    fn invalid_automation_is_rejected_before_render_and_cleared() -> Status {
        let (controls, mut kernel) = delayed();
        controls.queue(0, 1, 0.25)?;
        controls.queue(0, 8, 0.75)?;
        assert_eq!(
            kernel.process(&controls, 48_000.0, 8),
            Err(kAudioUnitErr_InvalidParameterValue)
        );
        kernel.process(&controls, 48_000.0, 8)?;
        assert_eq!(*kernel.params, [0.5]);
        controls.queue(0, 2, 0.25)?;
        controls.queue(0, 2, 0.75)?;
        kernel.process(&controls, 48_000.0, 8)?;
        assert_eq!(*kernel.params, [0.75]);
        Ok(())
    }

    #[test]
    fn only_deferred_changes_consume_capacity() -> Status {
        let (controls, _) = delayed();
        let value = || f32::from_bits(controls.params[0].load(Relaxed));
        controls.schedule(std::iter::repeat_n((0, 1, 0.5), MAX_CHANGES - 1))?;
        let batch = [(0, 0, 0.25), (0, 1, 0.75)];
        assert_eq!(controls.schedule(batch.into_iter()), Ok(()));
        assert_eq!(value(), 0.25);
        controls.queue(0, 0, 0.5)?;
        assert_eq!(controls.schedule(batch.into_iter()), Err(BUSY));
        assert_eq!(value(), 0.5);
        let _render = controls.render_scope(8);
        assert_eq!(controls.schedule(std::iter::once(batch[0])), Err(BUSY));
        assert_eq!(controls.pending()?.len(), MAX_CHANGES);
        Ok(())
    }

    #[test]
    fn full_reverse_batches_preserve_submission_order_at_every_offset() -> Status {
        let (controls, _) = delayed();
        let frames = MAX_CHANGES / 2;
        for value in [0.25, 0.75] {
            controls.schedule((0..frames).rev().map(|i| (0, i + 1, value)))?;
        }
        assert_eq!(controls.queue(0, 1, 0.5), Err(BUSY));
        let mut pending = controls.pending()?;
        order_changes(&mut pending);
        assert_eq!(pending.len(), MAX_CHANGES);
        for (i, pair) in pending.chunks_exact(2).enumerate() {
            assert_eq!([pair[0].offset, pair[1].offset], [i + 1; 2]);
            assert_eq!([pair[0].value, pair[1].value], [0.25, 0.75]);
        }
        Ok(())
    }
}
