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
        if self.exchange.load(Ordering::Acquire) & READY != 0 {
            active.0 = self.exchange.swap(active.0, Ordering::AcqRel) & !READY;
        }
        &self.slots[active.0]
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
