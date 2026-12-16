//! Immediate, sample-offset AU parameter events. No control advertises ramps.
use crate::{BUSY, Plugin, guard, kernel::MAX_CHANGES};
use objc2_audio_toolbox as au;
use std::mem::MaybeUninit;

// The bindings omit AudioUnitParameterEvent. Match AUComponent.h including
// the 16-byte eventValues union. Only immediate events use offset and value.
// Their last eight bytes can be uninitialized.
#[repr(C)]
pub(super) struct Event {
    scope: u32,
    element: u32,
    id: u32,
    kind: au::AUParameterEventType,
    offset: u32,
    value: f32,
    unused: [MaybeUninit<u32>; 2],
}

const _: () = assert!(size_of::<Event>() == 32 && align_of::<Event>() == 4);

/// # Safety
/// An aligned non-null pointer must reference the host's array of count AU events
/// for the duration of this call.
pub(super) unsafe extern "C" fn parameters(unit: &Plugin, events: *const Event, count: u32) -> i32 {
    if count == 0 {
        return 0;
    }
    if events.is_null() || !events.is_aligned() {
        return au::kAudioUnitErr_InvalidParameter;
    }
    if count as usize > MAX_CHANGES {
        return BUSY;
    }
    guard(|| {
        // SAFETY: The host lends this contiguous event list for the call.
        let events = unsafe { std::slice::from_raw_parts(events, count as usize) };
        let max_frames = unit.setup.try_borrow().map_err(|_| BUSY)?.max_frames;
        let limit = unit.controls.schedule_limit(max_frames);
        for event in events {
            let id = event.id as usize;
            if event.scope != au::kAudioUnitScope_Global
                || event.element != 0
                || id >= unit.desc.params.len()
                || unit.desc.setup_parameter() == Some(id)
            {
                return Err(au::kAudioUnitErr_InvalidParameter);
            }
            if event.kind != au::AUParameterEventType::ParameterEvent_Immediate
                || event.offset >= limit
                || !event.value.is_finite()
            {
                return Err(au::kAudioUnitErr_InvalidParameterValue);
            }
        }
        unit.controls.schedule(events.iter().map(|event| {
            (
                event.id as usize,
                event.offset as usize,
                event.value.clamp(0.0, 1.0),
            )
        }))
    })
}

#[cfg(test)]
pub(super) fn event(offset: u32, value: f32) -> Event {
    Event {
        scope: 0,
        element: 0,
        id: 0,
        kind: au::AUParameterEventType::ParameterEvent_Immediate,
        offset,
        value,
        unused: [MaybeUninit::uninit(); 2],
    }
}

#[cfg(test)]
pub(super) fn submit(unit: &Plugin, events: &[Event]) -> i32 {
    // SAFETY: The slice owns all events and is live throughout the call.
    unsafe { parameters(unit, events.as_ptr(), events.len() as u32) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Status;
    use std::sync::atomic::Ordering::Relaxed;

    #[test]
    fn scheduled_events_use_host_order_for_equal_offsets_and_reject_partial_batches() -> Status {
        let unit = crate::fixtures::stereo();
        unit.setup.borrow_mut().max_frames = 8;
        unit.initialize()?;
        let events = [event(0, 0.25), event(1, 0.5)];
        let misaligned = events.as_ptr().wrapping_byte_add(1);
        // SAFETY: The byte-shifted address has a full event's storage and
        // must fail the alignment check before any event is read.
        let status = unsafe { parameters(&unit, misaligned, 1) };
        assert_eq!(status, au::kAudioUnitErr_InvalidParameter);
        let value = || f32::from_bits(unit.controls.params[0].load(Relaxed));
        for bad in [
            event(8, 0.25),
            event(2, f32::NAN),
            Event {
                kind: au::AUParameterEventType::ParameterEvent_Ramped,
                ..event(0, 0.0)
            },
            Event {
                id: 1,
                ..event(3, 0.25)
            },
        ] {
            assert_ne!(submit(&unit, &[event(0, 0.0), event(7, 0.0), bad]), 0);
            assert_eq!(value(), 0.5);
        }
        assert_eq!(
            submit(
                &unit,
                &[event(5, 0.2), event(0, 1.5), event(5, 0.7), event(2, 0.1)]
            ),
            0
        );
        assert_eq!(value(), 1.0);
        unit.kernel
            .borrow_mut()
            .as_mut()
            .expect("initialized")
            .process(&unit.controls, 44_100.0, 8)?;
        assert_eq!(value(), 0.7);
        Ok(())
    }
}
