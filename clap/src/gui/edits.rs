//! Translate panel edits into the fixed parameter bank and host units.
use crate::controls::Bank;
use airwindows_clap_core::Gestures;
use airwindows_dsp::Metadata;
use airwindows_panel::Edit;
use clack_plugin::prelude::OutputEvents;

#[derive(Debug)]
pub(super) struct Edits(Gestures);

impl Edits {
    pub(super) fn new(count: usize) -> Self {
        Self(Gestures::new(count))
    }

    pub(super) fn send(&self, edit: Edit) {
        match edit {
            Edit::Begin(i) => self.0.begin(i, 0),
            Edit::Set(i, x) => self.0.set(i, x, 0),
            Edit::End(i) => self.0.end(i, 0),
            _ => {}
        }
    }

    pub(super) fn flush(&self, desc: &Metadata, bank: &Bank, out: &mut OutputEvents<'_>) {
        if self.0.flush_fixed(
            out,
            |i, x| bank.stage(i, x),
            |i, x| desc.params[i].host_value(f64::from(x)),
        ) {
            bank.commit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clack_plugin::{
        events::{
            event_types::{ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent},
            io::EventBuffer,
        },
        prelude::ClapId,
    };

    #[test]
    fn retries_keep_one_matched_gesture_and_the_latest_value() {
        let desc = airwindows_catalog::CATALOG
            .iter()
            .find(|m| m.name == "ConsoleX3")
            .expect("console");
        let bank = Bank::new(desc);
        let edits = Edits::new(desc.params.len());
        let id = desc.params.len() - 1;
        let send = |x| {
            edits.send(Edit::Begin(id));
            edits.send(Edit::Set(id, x));
            edits.send(Edit::End(id));
        };
        send(0.8);
        // No space for the first begin. No stray end may precede it.
        let mut no_space: Option<ParamValueEvent> = None;
        edits.flush(desc, &bank, &mut OutputEvents::from_buffer(&mut no_space));
        assert!(no_space.is_none());
        assert_eq!(bank.get(id), 0.8);
        send(0.6);
        let mut begin: Option<ParamGestureBeginEvent> = None;
        edits.flush(desc, &bank, &mut OutputEvents::from_buffer(&mut begin));
        assert!(begin.is_some());
        // A second gesture while the value and release are still queued.
        send(0.4);
        let mut value: Option<ParamValueEvent> = None;
        edits.flush(desc, &bank, &mut OutputEvents::from_buffer(&mut value));
        let value = value.expect("value before end");
        assert_eq!(value.param_id(), Some(ClapId::new(id as u32)));
        assert_eq!(
            value.value(),
            desc.params[id].host_value(f64::from(0.4_f32))
        );
        // Host has now received the value but still owes us space for end.
        send(0.2);
        let mut events = EventBuffer::with_capacity(8);
        edits.flush(desc, &bank, &mut events.as_output());
        assert_eq!(events.len(), 2);
        assert!(events[0].as_event::<ParamValueEvent>().is_some());
        assert!(events[1].as_event::<ParamGestureEndEvent>().is_some());
        assert_eq!(bank.get(id), 0.2);
        events.clear();
        edits.flush(desc, &bank, &mut events.as_output());
        assert!(events.is_empty());
    }
}
