//! Serialize VST3 stream reads, including reentrant host calls.
use super::State;
pub(crate) use airwindows_dsp::presets::ActivePreset;
use airwindows_dsp::{
    Metadata,
    presets::{PresetSlots, PresetWriter},
};
use atomic_refcell::AtomicRefCell;
use vst3::Steinberg::{kResultFalse, kResultOk, tresult};

pub(crate) struct Presets {
    slots: PresetSlots<State>,
    writer: AtomicRefCell<PresetWriter>,
}

impl Presets {
    pub(crate) fn new(desc: &'static Metadata) -> Self {
        Self {
            slots: PresetSlots::new(|| State::new(desc)),
            writer: AtomicRefCell::new(PresetWriter::default()),
        }
    }

    pub(crate) fn latest(&self) -> &State {
        self.slots.latest()
    }

    pub(crate) fn publish(&self, load: impl FnOnce(&State) -> tresult) -> tresult {
        let Ok(mut writer) = self.writer.try_borrow_mut() else {
            return kResultFalse;
        };
        self.slots
            .publish(&mut writer, |state| {
                let result = load(state);
                (result == kResultOk).then_some(()).ok_or(result)
            })
            .map_or_else(|error| error, |()| kResultOk)
    }

    pub(crate) fn begin_block(&self, active: &mut ActivePreset) -> &State {
        self.slots.begin_block(active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Engine, Precision};
    use airwindows_catalog::CATALOG;

    fn descriptor(name: &str) -> &'static Metadata {
        CATALOG.iter().find(|desc| desc.name == name).unwrap()
    }

    #[test]
    fn restore_inside_a_block_does_not_leak_to_the_next_automation_point() {
        let desc = &airwindows_validation::fixtures::RAMP;
        let mut engine = Engine::new(desc);
        assert!(engine.setup(48_000., 8, 0, Precision::Double));
        assert!(engine.activate(desc));
        let presets = Presets::new(desc);
        let next = State::new(desc);
        next.set(0, 0.625); // Increase gain and enable bypass together.
        next.set(next.bypass_id(), 1.);
        let bytes = next.encode();

        engine.left.fill(0.125);
        engine.right.fill(-0.0625);
        let active = presets.begin_block(&mut engine.preset);
        assert!(engine.render(active, 0..3, 8));
        assert_eq!(presets.publish(|s| s.restore(&bytes)), kResultOk);
        // The host's bypass echo at frame three belongs to the old block.
        active.set(active.bypass_id(), 0.);
        assert!(engine.render(active, 3..8, 8));
        assert_eq!(engine.left, [0.125; 8]);
        assert_eq!(engine.right, [-0.0625; 8]);
        assert_eq!(presets.latest().encode(), bytes);

        let activity = allocation_counter::measure(|| {
            let loaded = presets.begin_block(&mut engine.preset);
            assert_eq!(loaded.get(0), 0.625);
            assert_eq!(loaded.get(loaded.bypass_id()), 1.);
            assert!(engine.render(loaded, 0..8, 8));
        });
        assert_eq!(activity, allocation_counter::AllocationInfo::default());
        assert_eq!(engine.left, [0.125; 8]);
        assert_eq!(engine.right, [-0.0625; 8]);
    }

    #[test]
    fn the_last_complete_preset_wins_and_latency_updates_while_stopped() {
        let desc = &airwindows_validation::fixtures::SETUP_DELAY;
        let presets = Presets::new(desc);
        let mut current = ActivePreset::default();
        let first = presets.begin_block(&mut current);
        let original = first.encode();
        let next = State::new(desc);
        let id = desc.setup_parameter().unwrap() as u32;
        for choice in [1., 0., 1., 0.] {
            next.set(id, choice);
            let bytes = next.encode();
            assert_eq!(presets.publish(|s| s.restore(&bytes)), kResultOk);
            assert_eq!(presets.latest().latency(48_000.), next.latency(48_000.));
            assert_eq!(first.encode(), original);
        }
        assert_eq!(presets.publish(|s| s.restore(&[])), kResultFalse);
        assert_eq!(presets.latest().latency(48_000.), 0);
        let loaded = presets.begin_block(&mut current);
        assert_eq!(loaded.encode(), next.encode());
        assert_eq!(presets.publish(|s| s.restore(&original)), kResultOk);
        assert_eq!(loaded.latency(48_000.), 0);
        assert_eq!(presets.begin_block(&mut current).encode(), original);
    }

    #[test]
    fn concurrent_loads_cannot_rewrite_a_render_in_progress() {
        let desc = descriptor("ConsoleXChannel");
        let presets = Presets::new(desc);
        let pattern = |value| {
            let s = State::new(desc);
            for i in 0..s.len() {
                s.set(i as u32, value);
            }
            s.encode()
        };
        let chunks = [pattern(0.0), pattern(1.0)];
        let start = std::sync::Barrier::new(2);
        assert_eq!(presets.publish(|s| s.restore(&chunks[0])), kResultOk);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                start.wait();
                for i in 0..4_096 {
                    assert_eq!(presets.publish(|s| s.restore(&chunks[i % 2])), kResultOk);
                }
            });
            let mut current = ActivePreset::default();
            start.wait();
            for _ in 0..4_096 {
                let block = presets.begin_block(&mut current);
                let value = block.get(0);
                for id in 1..block.len() {
                    assert_eq!(block.get(id as u32), value);
                }
            }
        });
        assert_eq!(presets.latest().encode(), chunks[1]);
    }
}
