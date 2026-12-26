//! Polyphonic routing and block processing for VCV Rack 2.
//!
//! [Frame] crosses the product's C ABI. Supply normalized controls and linear
//! gains. [Processor] converts between ±5 V and ±1 audio, sampling modulation
//! once per block. Use [Engine] to publish a new rate, routing or effect
//! without allocating, freeing or locking in the audio callback.
//!
//! Adapted from rsAirwindowsConsolidated. See THIRD_PARTY.txt.
#![forbid(unsafe_code)]

mod routing;
#[cfg(test)]
mod tests;

use airwindows_dsp::{
    Descriptor, Effect,
    presets::{ActivePreset, PresetSlots, PresetWriter},
};
use atomic_refcell::AtomicRefCell;
use crossbeam_utils::atomic::AtomicCell;
pub use routing::{CABLES, CHANNELS, Frame, Port, Routing};
use std::{fmt, sync::Mutex};

/// Normalized knob slots in the native frame shared by the two panels.
pub const SLOTS: usize = 37;

const MAX_BLOCK: usize = 64;

struct Voice {
    effect: Box<dyn Effect>,
    left: [f64; MAX_BLOCK],
    right: [f64; MAX_BLOCK],
}

/// Independent voices for one effect at a fixed host rate and block size.
/// Construct and drop on a control thread. [Processor::step] only uses
/// preallocated buffers and the active processor state.
pub struct Processor {
    voices: Vec<Voice>,
    routing: Routing,
    size: usize,
    position: usize,
    controls: usize,
    active: usize,
    rate: f64,
}

impl fmt::Debug for Processor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Processor")
            .field("routing", &self.routing)
            .field("voices", &self.voices.len())
            .field("rate", &self.rate)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl Processor {
    /// Activate one stereo kernel for each possible voice. Returns `None`
    /// outside 44.1–192 kHz, for unsupported sizes or too many controls.
    /// Supported block sizes are 4, 8, 16, 32 and 64 frames.
    #[must_use]
    pub fn new(
        descriptor: &'static Descriptor,
        routing: Routing,
        size: usize,
        rate: f64,
    ) -> Option<Self> {
        if !(44_100.0..=192_000.0).contains(&rate) || !matches!(size, 4 | 8 | 16 | 32 | 64) {
            return None;
        }
        if descriptor.params.len() > SLOTS {
            return None;
        }
        let voices = (0..routing.capacity())
            .map(|_| Voice {
                effect: (descriptor.activate)(rate),
                left: [0.; MAX_BLOCK],
                right: [0.; MAX_BLOCK],
            })
            .collect();
        Some(Self {
            voices,
            routing,
            size,
            position: 0,
            controls: descriptor.params.len(),
            active: 0,
            rate,
        })
    }

    /// Process one Rack sample. Sample each voice's controls at the last
    /// input frame of each block. The adapter adds `size - 1` samples of delay.
    pub fn step<const CV: usize>(&mut self, frame: &mut Frame<CV>) {
        let count = self.routing.channels(&frame.inputs);
        self.routing.outputs(frame, count);
        if count < self.active {
            for voice in &mut self.voices[count..self.active] {
                voice.left.fill(0.);
                voice.right.fill(0.);
            }
        }
        self.active = count;
        let last = self.position + 1 == self.size;
        // At the block boundary the first processed sample is already available.
        // Each subsequent input overwrites the sample just returned, so a single
        // pair of buffers per voice gives the original N - 1 sample latency.
        let out = if last { 0 } else { self.position + 1 };
        for (i, voice) in self.voices[..count].iter_mut().enumerate() {
            let [l, r] = self.routing.read(frame, i);
            voice.left[self.position] = l;
            voice.right[self.position] = r;
            if last {
                let mut values = [0.; SLOTS];
                for (j, value) in values[..self.controls].iter_mut().enumerate() {
                    *value = frame.value(j, i);
                }
                voice.effect.process_f32(
                    self.rate,
                    &values[..self.controls],
                    &mut voice.left[..self.size],
                    &mut voice.right[..self.size],
                );
            }
            self.routing
                .write(frame, i, [voice.left[out], voice.right[out]]);
        }
        self.position = out;
    }
}

// Replacing a large reverb can retire several megabytes per channel. Publish
// entire sets of voices together. Only control operations allocate or drop them.
type Slot = AtomicCell<Option<Box<Processor>>>;
const _: () = assert!(Slot::is_lock_free());

/// Exchange complete processors between a control thread and one audio
/// thread. Only [Engine::set] takes a mutex or releases an old voice bank.
pub struct Engine {
    slots: PresetSlots<Slot>,
    writer: Mutex<PresetWriter>,
    cursor: AtomicRefCell<ActivePreset>,
}
impl fmt::Debug for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Engine").finish_non_exhaustive()
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            slots: PresetSlots::new(|| Slot::new(None)),
            writer: Mutex::default(),
            cursor: AtomicRefCell::default(),
        }
    }
}

impl Engine {
    /// Publish a prepared bank, or `None` to silence the outputs. Call only
    /// on the control thread. The next audio sample picks up the latest bank.
    pub fn set(&self, processor: Option<Processor>) {
        let mut writer = self
            .writer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let next = processor.map(Box::new);
        let Ok(()) = self.slots.publish(&mut writer, |slot| {
            slot.store(next);
            Ok::<_, std::convert::Infallible>(())
        });
    }

    /// Process one sample. Return silence before activation or on reentry.
    pub fn step<const CV: usize>(&self, frame: &mut Frame<CV>) {
        let Ok(mut cursor) = self.cursor.try_borrow_mut() else {
            frame.clear();
            return;
        };
        let slot = self.slots.begin_block(&mut cursor);
        let Some(mut processor) = slot.take() else {
            frame.clear();
            return;
        };
        processor.step(frame);
        slot.store(Some(processor));
    }
}
