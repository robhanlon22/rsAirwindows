//! Exchange complete presets between the UI and the audio thread.
//!
//! One slot belongs to the current block, one to the host loading a preset,
//! and one is available to exchange. The host can finish any number of
//! loads during a render. Only the last success reaches the next block.
#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicUsize, Ordering};

const READY: usize = 1 << 2;

/// Private cursor held by the audio processor across successive callbacks.
#[derive(Debug, Default)]
pub struct ActivePreset(usize);

/// Three preallocated banks. The control thread serializes publications
/// and the audio thread owns one persistent [ActivePreset] for these slots.
#[derive(Debug)]
pub struct PresetSlots<T> {
    slots: [T; 3],
    exchange: AtomicUsize,
    latest: AtomicUsize,
}

impl<T> PresetSlots<T> {
    /// Allocate three independent, initially identical sets of controls.
    pub fn new(mut create: impl FnMut() -> T) -> Self {
        Self {
            slots: std::array::from_fn(|_| create()),
            exchange: AtomicUsize::new(1),
            latest: AtomicUsize::new(0),
        }
    }

    /// A completed load is immediately visible to saves and UI queries.
    pub fn latest(&self) -> &T {
        &self.slots[self.latest.load(Ordering::Acquire)]
    }

    /// Publish a complete replacement after a successful read.
    /// The caller holds its writer guard across this operation.
    ///
    /// # Errors
    /// Propagates the loader's error without publishing partial changes.
    pub fn publish<E>(
        &self,
        writer: &mut PresetWriter,
        load: impl FnOnce(&T) -> Result<(), E>,
    ) -> Result<(), E> {
        let index = writer.0;
        load(&self.slots[index])?;
        writer.0 = self.exchange.swap(index | READY, Ordering::AcqRel) & !READY;
        self.latest.store(index, Ordering::Release);
        Ok(())
    }

    /// Acquire at most one pending preset, once per block. A preset loaded
    /// during this block cannot overwrite the active bank.
    pub fn begin_block(&self, active: &mut ActivePreset) -> &T {
        self.acquire(active).0
    }

    /// Acquire the current controls and report whether a new preset supersedes
    /// any outstanding edits held by the caller.
    pub fn acquire(&self, active: &mut ActivePreset) -> (&T, bool) {
        let changed = self.exchange.load(Ordering::Acquire) & READY != 0;
        if changed {
            active.0 = self.exchange.swap(active.0, Ordering::AcqRel) & !READY;
        }
        (&self.slots[active.0], changed)
    }
}

/// Control-thread cursor paired with the audio thread's [ActivePreset].
#[derive(Debug)]
pub struct PresetWriter(usize);

impl Default for PresetWriter {
    fn default() -> Self {
        Self(2)
    }
}

/// Groups atomic control words into a single publication. Writers must be
/// serialized by the adapter and must never call the host while publishing.
/// Only the non-realtime reader retries. One change to a single atomic word
/// needs no transaction when it is already serialized with group edits.
#[derive(Debug, Default)]
pub struct Revision(std::sync::atomic::AtomicU64);

impl Revision {
    /// Commit a prevalidated group using only infallible atomic stores.
    pub fn publish(&self, store: impl FnOnce()) {
        struct Commit<'a>(&'a std::sync::atomic::AtomicU64);
        impl Drop for Commit<'_> {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::Release);
            }
        }

        self.0.fetch_add(1, Ordering::Relaxed);
        // A reader seeing any of the following relaxed stores must also
        // observe the odd generation (or a later one) at its final check.
        std::sync::atomic::fence(Ordering::Release);
        let _commit = Commit(&self.0);
        store();
    }

    /// Copy atomic words on the control thread before doing any host I/O.
    /// The closure must completely overwrite the destination on each attempt.
    pub fn read(&self, mut copy: impl FnMut()) {
        loop {
            let start = self.0.load(Ordering::Acquire);
            if start & 1 == 0 {
                copy();
                std::sync::atomic::fence(Ordering::Acquire);
                if self.0.load(Ordering::Relaxed) == start {
                    return;
                }
            }
            std::hint::spin_loop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_across_a_publication_recopies_every_word() {
        let revision = Revision::default();
        let pair = [AtomicUsize::new(0), AtomicUsize::new(0)];
        let mut saved = [0; 2];
        let mut count = 0;
        revision.read(|| {
            count += 1;
            saved[0] = pair[0].load(Ordering::Relaxed);
            if count == 1 {
                revision.publish(|| {
                    pair[0].store(1, Ordering::Relaxed);
                    pair[1].store(2, Ordering::Relaxed);
                });
            }
            saved[1] = pair[1].load(Ordering::Relaxed);
        });
        assert_eq!(count, 2);
        assert_eq!(saved, [1, 2]);
    }
}
