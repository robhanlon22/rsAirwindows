//! Real Linux embedding via the two LV2 entry points. Host callbacks stay
//! on this thread. Synthetic input is opt-in on a private Xvfb display.
use super::{CStr, Descriptor, Instance, LV2UI_Descriptor, Result};
use airwindows_host_kit::Window;
use anyhow::{Context, ensure};
use lv2_sys::{
    LV2_Feature, LV2_INSTANCE_ACCESS_URI, LV2_UI__idleInterface, LV2_UI__parent, LV2_UI__resize,
    LV2_UI__touch, LV2UI_Handle, LV2UI_Idle_Interface, LV2UI_Resize, LV2UI_Touch,
};
use std::{
    cell::Cell,
    ffi::c_void,
    ptr::{null, null_mut},
};

#[derive(Default)]
struct Host {
    size: Cell<(i32, i32)>,
    begin: Cell<Option<u32>>,
    value: Cell<Option<(u32, f32)>>,
    end: Cell<Option<u32>>,
}

unsafe extern "C" fn size(data: *mut c_void, w: i32, h: i32) -> i32 {
    // SAFETY: The host supplies its own live callback context.
    let Some(host) = (unsafe { data.cast::<Host>().as_ref() }) else {
        return 1;
    };
    host.size.set((w, h));
    0
}

unsafe extern "C" fn write(
    data: *mut c_void,
    port: u32,
    n: u32,
    format: u32,
    buffer: *const c_void,
) {
    // SAFETY: The instance holds a borrow of the original UI-thread context.
    if let Some(host) = unsafe { data.cast::<Host>().as_ref() }
        && n == 4
        && format == 0
        && !buffer.is_null()
    {
        // SAFETY: A protocol zero event contains a single float.
        let value = unsafe { buffer.cast::<f32>().read_unaligned() };
        host.value.set(Some((port, value)));
    }
}

unsafe extern "C" fn touch(data: *mut c_void, port: u32, grabbed: bool) {
    // SAFETY: The same host context is borrowed through UI cleanup.
    if let Some(host) = unsafe { data.cast::<Host>().as_ref() } {
        let target = if grabbed { &host.begin } else { &host.end };
        target.set(Some(port));
    }
}

struct Attached {
    handle: LV2UI_Handle,
    close: unsafe extern "C" fn(LV2UI_Handle),
}

impl Drop for Attached {
    fn drop(&mut self) {
        // SAFETY: Return the original allocation before its native parent or host is dropped.
        unsafe { (self.close)(self.handle) };
    }
}

pub(super) fn check(
    parent: &mut Window,
    instance: &Instance<'_>,
    ui: &LV2UI_Descriptor,
    path: &CStr,
    desc: &Descriptor,
) -> Result<()> {
    let open = ui.instantiate.context("UI open")?;
    let close = ui.cleanup.context("UI close")?;
    let event = ui.port_event.context("UI control event")?;
    let ext = ui.extension_data.context("UI extension")?;
    // SAFETY: The queried static interfaces are borrowed until the library unloads.
    let (poll, resize) = unsafe {
        let idle = ext(LV2_UI__idleInterface.as_ptr().cast())
            .cast::<LV2UI_Idle_Interface>()
            .as_ref()
            .context("idle interface")?;
        let resize = ext(LV2_UI__resize.as_ptr().cast())
            .cast::<LV2UI_Resize>()
            .as_ref()
            .context("resize interface")?;
        (
            idle.idle.context("idle")?,
            resize.ui_resize.context("resize")?,
        )
    };
    for pass in 0..2 {
        let host = Host::default();
        let handle = (&raw const host).cast_mut().cast();
        let sizing = LV2UI_Resize {
            handle,
            ui_resize: Some(size),
        };
        let gesture = LV2UI_Touch {
            handle,
            touch: Some(touch),
        };
        let feature = |key: &[u8], data| LV2_Feature {
            URI: key.as_ptr().cast(),
            data,
        };
        let features = [
            feature(LV2_UI__parent, parent.ptr()),
            feature(LV2_INSTANCE_ACCESS_URI, instance.handle),
            feature(LV2_UI__resize, (&raw const sizing).cast_mut().cast()),
            feature(LV2_UI__touch, (&raw const gesture).cast_mut().cast()),
            feature(LV2_UI__idleInterface, null_mut()),
        ];
        let mut list = features.each_ref().map(std::ptr::from_ref).to_vec();
        list.push(null());
        let mut widget = null_mut();
        // SAFETY: The UI borrows only features kept alive by this frame and
        // the matching instance. The host explicitly releases it before the parent.
        let view = unsafe {
            open(
                ui,
                instance.api.URI,
                path.as_ptr(),
                Some(write),
                handle,
                &raw mut widget,
                list.as_ptr(),
            )
        };
        ensure!(!view.is_null(), "editor declined host");
        let child = Attached {
            handle: view,
            close,
        };
        ensure!(!widget.is_null());
        let (w, h) = host.size.get();
        parent.resize_and_verify(w.try_into()?, h.try_into()?)?;
        // SAFETY: These callbacks use the matching live handle on its owner thread.
        unsafe {
            ensure!(poll(view) == 0);
            ensure!(resize(view, -1, h) != 0);
        }
        for (width, height) in [(1120, 245), (320, 720)] {
            // SAFETY: Both the child and resize interface remain live.
            ensure!(unsafe { resize(view, width, height) } == 0);
            parent.resize_and_verify(width.try_into()?, height.try_into()?)?;
        }
        if desc.name == "ConsoleX2Pre" {
            // Port 6 is the third control, High, expressed as a percentage.
            // A stopped engine must still show incoming automation.
            let knob = (16, 239, 61, 63);
            let before = parent.plot(knob)?;
            let value = if pass == 0 { 20_f32 } else { 35_f32 };
            // SAFETY: Protocol zero borrows a single float for this synchronous call.
            unsafe { event(view, 6, 4, 0, (&raw const value).cast()) };
            parent.verify_update(knob, &before)?;
            ensure!(host.value.get().is_none(), "echoed the host change");
            if std::env::var("RSAIRWINDOWS_XVFB_DRAG").as_deref() == Ok("1") {
                parent.drag((46, 268), (46, 227), pass, || {
                    // SAFETY: Idle is called on the UI thread before cleanup.
                    unsafe { poll(view) };
                    let count = usize::from(host.begin.get().is_some())
                        + usize::from(host.value.get().is_some());
                    (count, host.end.get().is_some())
                })?;
                ensure!(host.begin.get() == Some(6) && host.end.get() == Some(6));
                let (port, edit) = host.value.get().context("missing knob write")?;
                ensure!(
                    port == 6 && edit > value && edit <= 100.,
                    "bad high control {port} {edit}"
                );
            }
        }
        for (w, h) in [((3 * w + 2) / 4, (3 * h + 2) / 4), (w, h)] {
            // SAFETY: The host and child remain attached throughout both resizes.
            let status = unsafe { resize(view, w, h) };
            ensure!(status == 0, "declined {w} by {h}");
            parent.resize_and_verify(w.try_into()?, h.try_into()?)?;
        }
        drop(child);
        parent.detached()?;
    }
    Ok(())
}
