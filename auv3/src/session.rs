//! The host, editor and render block share normalized controls and the
//! console feed. State recall publishes one complete bank per block.
#![forbid(unsafe_code)]
use crate::COUNT;
use airwindows_dsp::{
    Descriptor,
    presets::{PresetSlots, PresetWriter, Revision},
};
use airwindows_panel::{Factory, Feed};
use atomic_refcell::AtomicRefCell;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed},
};

pub(super) struct Bank {
    params: Box<[AtomicU32]>,
    pub bypass: AtomicBool,
    revision: Revision,
}

impl Bank {
    fn new(desc: &Descriptor) -> Self {
        Self {
            params: desc
                .params
                .iter()
                .map(|p| AtomicU32::new(p.default.to_bits()))
                .collect(),
            bypass: AtomicBool::new(false),
            revision: Revision::default(),
        }
    }

    pub(super) fn value(&self, i: usize) -> f32 {
        self.params
            .get(i)
            .map_or(0., |p| f32::from_bits(p.load(Relaxed)))
    }

    pub(super) fn set(&self, i: usize, value: f32) {
        if value.is_finite()
            && let Some(p) = self.params.get(i)
        {
            p.store(value.clamp(0., 1.).to_bits(), Relaxed);
        }
    }

    pub(super) fn publish(&self, mut mask: u64, values: &[f32; COUNT]) {
        if mask == 0 {
            return;
        }
        self.revision.publish(|| {
            while mask != 0 {
                let i = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                self.set(i, values[i]);
            }
        });
    }
}

pub(super) struct Session {
    pub desc: &'static Descriptor,
    pub editor: Option<Factory>,
    pub feed: Option<Arc<Feed>>,
    pub banks: PresetSlots<Bank>,
    writer: AtomicRefCell<PresetWriter>,
    pub rate: AtomicU64,
}

impl Session {
    pub(super) fn new(desc: &'static Descriptor) -> Arc<Self> {
        let editor = airwindows_catalog::entries()
            .find(|e| e.metadata.key == desc.key)
            .filter(|e| e.has_editor())
            .map(|_| airwindows_editor::EDITOR);
        Arc::new(Self {
            desc,
            editor,
            feed: Factory::stream(editor, desc),
            banks: PresetSlots::new(|| Bank::new(desc)),
            writer: AtomicRefCell::default(),
            rate: AtomicU64::new(44_100f64.to_bits()),
        })
    }

    pub(super) fn rate(&self) -> f64 {
        f64::from_bits(self.rate.load(Relaxed))
    }

    pub(super) fn value(&self, i: usize) -> f32 {
        self.banks.latest().value(i)
    }

    pub(super) fn latency(&self) -> u32 {
        self.desc.configured_latency(self.rate(), |i| self.value(i))
    }

    pub(super) fn state_len(&self) -> usize {
        5 + self.desc.params.len() * 4
    }

    pub(super) fn state(&self) -> Vec<u8> {
        let bank = self.banks.latest();
        let mut bytes = Vec::with_capacity(self.state_len());
        bytes.extend_from_slice(b"rs01");
        bank.revision.read(|| {
            bytes.truncate(4);
            bytes.push(u8::from(bank.bypass.load(Relaxed)));
            for value in &bank.params {
                bytes.extend(value.load(Relaxed).to_le_bytes());
            }
        });
        bytes
    }

    pub(super) fn defaults(&self) -> bool {
        let mut bytes = Vec::with_capacity(self.state_len());
        bytes.extend_from_slice(b"rs01\0");
        for p in self.desc.params {
            bytes.extend(p.default.to_le_bytes());
        }
        self.restore(&bytes)
    }

    pub(super) fn restore(&self, bytes: &[u8]) -> bool {
        if bytes.len() != self.state_len() || !bytes.starts_with(b"rs01") || bytes[4] > 1 {
            return false;
        }
        let words = bytes[5..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&v| f32::from_le_bytes(v));
        if !words.clone().all(|v| (0.0..=1.0).contains(&v)) {
            return false;
        }
        let Ok(mut writer) = self.writer.try_borrow_mut() else {
            return false;
        };
        self.banks
            .publish(&mut writer, |bank| {
                bank.revision.publish(|| {
                    bank.bypass.store(bytes[4] != 0, Relaxed);
                    for (i, v) in words.enumerate() {
                        bank.set(i, v);
                    }
                });
                Ok::<(), ()>(())
            })
            .is_ok()
    }
}
