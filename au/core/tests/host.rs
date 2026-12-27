//! Test the host boundary without instantiating a processor.
#![cfg(target_os = "macos")]
use airwindows_au_core::{List, Listeners, Operation, RenderKey, output};
use objc2_audio_toolbox::{self as au, AudioUnit};
use objc2_core_audio_types::{AudioBuffer, AudioTimeStamp, AudioTimeStampFlags as Flags};
use std::cell::Cell;
use std::ffi::c_void;
use std::mem::MaybeUninit;
use std::ptr::{NonNull, null_mut};

#[test]
fn planar_output_checks_headers_before_access_and_respects_allocation_policy() {
    let mut samples = [0.0_f64; 2];
    let mut list = List {
        count: 2,
        buffers: std::array::from_fn(|i| AudioBuffer {
            mNumberChannels: 1,
            mDataByteSize: 8,
            mData: std::ptr::from_mut(&mut samples[i]).cast(),
        }),
    };
    let mut data = NonNull::from(&mut list).cast();
    // SAFETY: The list is exclusive and contains two initialized headers.
    unsafe {
        assert!(output(&mut data, 3, 8, true).is_err());
        assert!(output(&mut data, 1, 8, true).is_err());
        assert!(output(&mut data, 2, 16, true).is_err());
        let planes = output(&mut data, 2, 8, false).expect("two valid buffers");
        planes[1].mData = null_mut();
        planes[1].mNumberChannels = 0;
        planes[1].mDataByteSize = 0;
        assert!(output(&mut data, 2, 8, false).is_err());
        let planes = output(&mut data, 2, 8, true).expect("unit can supply storage");
        assert_eq!(planes[1].mNumberChannels, 1);
        planes[0].mNumberChannels = 0;
        assert!(output(&mut data, 2, 8, true).is_err());
        list.buffers[0].mNumberChannels = 1;
        list.buffers[1].mNumberChannels = 2;
        let mut data = NonNull::from(&mut list).cast();
        assert!(output(&mut data, 2, 8, true).is_err());
    }
}

#[test]
fn only_valid_fields_of_a_partial_timestamp_are_read() {
    let mut stamp = MaybeUninit::<AudioTimeStamp>::uninit();
    let ptr = stamp.as_mut_ptr();
    // SAFETY: Each flag and its corresponding field are initialized first.
    unsafe {
        (&raw mut (*ptr).mFlags).write(Flags::HostTimeValid);
        (&raw mut (*ptr).mHostTime).write(17);
        let time = NonNull::new(ptr).expect("timestamp storage");
        let render = Operation::Render(0);
        let first = RenderKey::new(render, time, 32, 5);
        assert!(first.is_some());
        (&raw mut (*ptr).mSampleTime).write(f64::NAN);
        (&raw mut (*ptr).mFlags).write(Flags::SampleTimeValid | Flags::HostTimeValid);
        assert_eq!(RenderKey::new(render, time, 32, 5), first);
        assert_ne!(RenderKey::new(render, time, 32, 6), first);
        assert!(RenderKey::new(render, time, 0, 5).is_none());
        assert!(RenderKey::new(Operation::Render(1), time, 32, 5).is_none());
        assert!(RenderKey::new(Operation::Process, time, 32, 5).is_none());
    }
}

#[test]
fn notifications_are_allocation_free_and_reentrant_changes_never_wait() {
    struct Observer {
        listeners: Listeners,
        calls: Cell<u32>,
        status: Cell<Result<(), i32>>,
    }
    unsafe extern "C" fn callback(ctx: *mut c_void, unit: AudioUnit, id: u32, _: u32, _: u32) {
        // SAFETY: This test uses the address of Observer as its mock AU instance.
        let observer = unsafe { &*unit.cast::<Observer>() };
        observer
            .calls
            .set(observer.calls.get() + if ctx.is_null() { 1 } else { 10 });
        observer
            .status
            .set(observer.listeners.remove(id, Some(callback), None));
    }
    let observer = Observer {
        listeners: Listeners::default(),
        calls: Cell::new(0),
        status: Cell::new(Ok(())),
    };
    let listeners = &observer.listeners;
    let instance: AudioUnit = std::ptr::from_ref(&observer).cast_mut().cast();
    // SAFETY: Observer and its opaque pointers outlive all registrations.
    unsafe {
        listeners
            .add(9, Some(callback), null_mut())
            .expect("null context");
        listeners
            .add(9, Some(callback), instance.cast())
            .expect("other context");
        let measured = allocation_counter::measure(|| listeners.notify(instance, 9, 0, 0));
        assert_eq!(measured.count_total, 0);
        assert_eq!(observer.calls.get(), 11);
        assert_eq!(
            observer.status.get(),
            Err(au::kAudioUnitErr_CannotDoInCurrentContext)
        );
        listeners
            .remove(9, Some(callback), Some(null_mut()))
            .expect("exact removal");
        listeners.notify(instance, 9, 0, 0);
        assert_eq!(observer.calls.get(), 21);
        listeners
            .remove(9, Some(callback), None)
            .expect("all contexts");
        listeners.notify(instance, 9, 0, 0);
        assert_eq!(observer.calls.get(), 21);
    }
}
