//! UI edits are posted atomically. The host can accept as little as one
//! event per flush without losing gesture edges or reapplying old values.
use clack_plugin::{
    events::event_types::{ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent},
    prelude::*,
};
use std::sync::atomic::{
    AtomicU64,
    Ordering::{Acquire, Relaxed, Release},
};

const BEGIN: u64 = 1 << 32;
const SET: u64 = 1 << 33;
const END: u64 = 1 << 34;
const VALUE: u64 = 0xffff_ffff;
// The high 29 bits travel with a batch through both pending and retry.
// Reactivating a processor keeps this tag. Selecting or restoring replaces it.
const SELECTION: u64 = !(BEGIN | SET | END | VALUE);

// Concatenate two ordered batches, coalescing a release followed by a
// fresh press into one gesture. If a begin reached the host, neither a
// second begin nor an end before the latest pending value can overtake it.
fn append(old: u64, new: u64) -> u64 {
    if new == 0 {
        return old;
    }
    if (old ^ new) & SELECTION != 0 {
        return new;
    }
    let boundary = old & END != 0 && new & BEGIN != 0;
    let edges = if boundary {
        (old & BEGIN) | (new & END)
    } else {
        (old | new) & (BEGIN | END)
    };
    let value = if new & SET != 0 { new } else { old };
    edges | (value & (SET | VALUE)) | (new & SELECTION)
}

#[derive(Debug, Default)]
struct Slot {
    pending: AtomicU64,
    retry: AtomicU64,
    // A Begin delivered to the host needs one End even across a restore.
    open: AtomicU64,
}

/// One bounded mailbox per parameter. Producers run on the UI thread.
/// Call one flush method from the serialized CLAP process/flush callback.
///
/// A selection token identifies controls that belong to the same effect
/// and state. Its low 29 bits travel atomically with the normalized value
/// and gesture flags. Change it on effect selection or state restore.
/// Use zero for products with a fixed set of parameters.
#[derive(Debug)]
pub struct Gestures {
    slots: Box<[Slot]>,
}

fn tag(selection: u64) -> u64 {
    selection << SELECTION.trailing_zeros()
}

impl Gestures {
    /// Allocate one mailbox per parameter outside the audio callback.
    #[must_use]
    pub fn new(count: usize) -> Self {
        Self {
            slots: (0..count).map(|_| Slot::default()).collect(),
        }
    }

    /// Whether a delivered gesture still needs a release.
    #[must_use]
    pub fn has_open_gesture(&self) -> bool {
        self.slots.iter().any(|slot| slot.open.load(Relaxed) != 0)
    }

    /// Start a gesture on the editor thread. Unknown slots are ignored.
    pub fn begin(&self, index: usize, selection: u64) {
        self.send(index, BEGIN | tag(selection));
    }

    /// Coalesce successive values from the editor. Unknown slots are ignored.
    pub fn set(&self, index: usize, value: f32, selection: u64) {
        self.send(index, SET | u64::from(value.to_bits()) | tag(selection));
    }

    /// Finish the gesture on the editor thread. Unknown slots are ignored.
    pub fn end(&self, index: usize, selection: u64) {
        self.send(index, END | tag(selection));
    }

    fn send(&self, index: usize, event: u64) {
        if let Some(slot) = self.slots.get(index) {
            let _ = slot
                .pending
                .try_update(Release, Relaxed, |bits| Some(append(bits, event)));
        }
    }

    /// Deliver changes already applied by the editor. Close any gestures
    /// that belong to a former selection before starting a new one.
    pub fn flush_selected(&self, out: &mut OutputEvents<'_>, selection: impl Fn() -> u64) {
        self.flush(out, selection, |_, _| {}, |_, value| f64::from(value));
    }

    /// Stage each new edit once and report the latest value in host units,
    /// including retries. Returns true if the caller needs to commit changes.
    #[must_use]
    pub fn flush_fixed(
        &self,
        out: &mut OutputEvents<'_>,
        stage: impl FnMut(usize, f32),
        host_value: impl Fn(usize, f32) -> f64,
    ) -> bool {
        self.flush(out, || 0, stage, host_value)
    }

    fn flush(
        &self,
        out: &mut OutputEvents<'_>,
        current: impl Fn() -> u64,
        mut stage: impl FnMut(usize, f32),
        host_value: impl Fn(usize, f32) -> f64,
    ) -> bool {
        let mut changed = false;
        for (index, slot) in self.slots.iter().enumerate() {
            let event = slot.pending.swap(0, Acquire);
            let old = slot.retry.load(Relaxed);
            let mut open = slot.open.load(Relaxed);
            if event | old | open == 0 {
                continue;
            }
            let id = ClapId::new(index as u32);
            let selection = tag(current());
            if event & SET != 0 && event & SELECTION == selection {
                stage(index, f32::from_bits(event as u32));
                changed = true;
            }
            let mut event = append(old, event);
            if event & SELECTION != selection {
                event = 0;
            }
            if open != 0 && open & SELECTION != selection {
                if out.try_push(ParamGestureEndEvent::new(0, id)).is_err() {
                    slot.retry.store(event, Relaxed);
                    continue;
                }
                open = 0;
            }
            // Retry only undelivered events, preserving the newest value.
            // The host may have room for just one event at a time.
            if event & BEGIN != 0 && out.try_push(ParamGestureBeginEvent::new(0, id)).is_ok() {
                event &= !BEGIN;
                open = BEGIN | selection;
            }
            if event & (BEGIN | SET) == SET {
                let value = host_value(index, f32::from_bits(event as u32));
                if tag(current()) != selection
                    || out
                        .try_push(ParamValueEvent::new(0, id, Pckn::match_all(), value))
                        .is_ok()
                {
                    event &= !(SET | VALUE);
                }
            }
            if event & (BEGIN | SET | END) == END
                && (open == 0 || out.try_push(ParamGestureEndEvent::new(0, id)).is_ok())
            {
                open = 0;
                event = 0;
            }
            if event & !SELECTION == 0 {
                event = 0;
            }
            slot.open.store(open, Relaxed);
            slot.retry.store(event, Relaxed);
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drag_restarted_between_callbacks_has_no_duplicate_begin() {
        assert_eq!(append(END, BEGIN), 0);
        assert_eq!(append(BEGIN | END, BEGIN), BEGIN);
        assert_eq!(
            append(BEGIN | SET | 123 | END, BEGIN | END | SET | 45),
            BEGIN | SET | 45 | END
        );
    }
}
