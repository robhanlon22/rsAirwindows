//! CLAP child creation and constrained output event queues.
use airwindows_clap_core::{Child, Gestures, preferred_api, supports};
use clack_extensions::gui::{GuiApiType, Window};
use clack_plugin::{
    events::{
        event_types::{ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent},
        io::EventBuffer,
    },
    prelude::{OutputEvents, PluginError},
};
use std::{ptr, rc::Rc};

const FAILED: PluginError = PluginError::Message("test setup failed");

// The fake native token is never passed to an OS call.
fn parent() -> Window<'static, 'static> {
    Window::from_generic_ptr(
        preferred_api().expect("native API").api_type,
        ptr::dangling_mut(),
    )
}

#[test]
fn setup_and_attachment_are_retryable_and_cleanup_releases_the_view() {
    let mut config = preferred_api().expect("native API");
    assert!(supports(config));
    config.is_floating = true;
    assert!(!supports(config));
    let child = Child::<u32, ()>::default();
    assert!(
        child
            .attach(parent(), |_, _| panic!("unexpected open"))
            .is_err()
    );
    assert!(child.create(|| Err(FAILED)).is_err());
    assert!(child.set_size(35).is_err());
    child.create(|| Ok(42)).expect("create");
    assert!(child.create(|| panic!("duplicate setup")).is_err());
    let foreign = if cfg!(windows) {
        GuiApiType::COCOA
    } else {
        GuiApiType::WIN32
    };
    for window in [
        Window::from_generic_ptr(config.api_type, ptr::null_mut()),
        Window::from_generic_ptr(foreign, ptr::dangling_mut()),
    ] {
        assert!(
            child
                .attach(window, |_, _| panic!("invalid parent"))
                .is_err()
        );
    }
    assert!(child.attach(parent(), |_, _| Err(FAILED)).is_err());
    assert!(child.is_created());
    assert!(!child.is_attached());
    child.set_size(57).expect("resize");
    child
        .attach(parent(), |_, size| {
            assert_eq!(size, 57);
            assert!(
                child
                    .attach(parent(), |_, _| panic!("nested open"))
                    .is_err()
            );
            Ok(Rc::new(()))
        })
        .expect("open");
    let weak = Rc::downgrade(&child.view().expect("open view"));
    assert!(child.is_attached());
    assert!(
        child
            .attach(parent(), |_, _| panic!("duplicate open"))
            .is_err()
    );
    child.destroy();
    assert!(weak.upgrade().is_none());
    assert!(child.size().is_none());
    child.create(|| Ok(77)).expect("reopen");
    assert_eq!(child.size(), Some(77));
}

#[test]
fn callbacks_can_close_and_recreate_the_child_without_resurrecting_the_old_view() {
    let child = Child::<u32, ()>::default();
    assert!(
        child
            .create(|| {
                child.destroy();
                Ok(1)
            })
            .is_err()
    );
    child.create(|| Ok(2)).expect("start over");
    assert!(
        child
            .attach(parent(), |_, _| {
                child.destroy();
                child.create(|| Ok(3))?;
                Ok(Rc::new(()))
            })
            .is_err()
    );
    assert_eq!(child.size(), Some(3));
    assert!(!child.is_attached());
}

#[test]
fn switching_selections_releases_old_gestures_before_reporting_new_edits() {
    let gestures = Gestures::new(1);
    let send = |selection, value| {
        gestures.begin(0, selection);
        gestures.set(0, value, selection);
        gestures.end(0, selection);
    };
    send(1, 0.8);
    let mut begin: Option<ParamGestureBeginEvent> = None;
    gestures.flush_selected(&mut OutputEvents::from_buffer(&mut begin), || 1);
    assert!(begin.is_some());
    assert!(gestures.has_open_gesture());
    let mut full: Option<ParamValueEvent> = None;
    gestures.flush_selected(&mut OutputEvents::from_buffer(&mut full), || 2);
    assert!(full.is_none());
    send(2, 0.25);
    let mut events = EventBuffer::with_capacity(8);
    gestures.flush_selected(&mut events.as_output(), || 2);
    assert_eq!(events.len(), 4);
    assert!(events[0].as_event::<ParamGestureEndEvent>().is_some());
    assert!(events[1].as_event::<ParamGestureBeginEvent>().is_some());
    assert_eq!(
        events[2]
            .as_event::<ParamValueEvent>()
            .expect("latest")
            .value(),
        0.25
    );
    assert!(events[3].as_event::<ParamGestureEndEvent>().is_some());
    assert!(!gestures.has_open_gesture());
}

#[test]
fn retry_does_not_stage_an_edit_twice_or_allocate_in_flush() {
    let gestures = Gestures::new(1);
    gestures.set(0, 0.125, 0);
    let mut denied: Option<ParamGestureBeginEvent> = None;
    let mut calls = 0;
    let info = allocation_counter::measure(|| {
        assert!(gestures.flush_fixed(
            &mut OutputEvents::from_buffer(&mut denied),
            |_, _| calls += 1,
            |_, x| f64::from(x) * 8.,
        ));
    });
    assert_eq!(info.count_total, 0);
    assert_eq!(calls, 1);
    let mut value: Option<ParamValueEvent> = None;
    assert!(!gestures.flush_fixed(
        &mut OutputEvents::from_buffer(&mut value),
        |_, _| panic!("staged twice"),
        |_, x| f64::from(x) * 8.,
    ));
    assert_eq!(value.expect("retried").value(), 1.);
}
