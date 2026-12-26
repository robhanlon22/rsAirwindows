//! Parent an in-process LV2 editor on X11. A small native wrapper owns the
//! XID returned to the host and outlives the plug-in's editor.
use crate::feature;
use lv2_sys::{
    LV2_Feature, LV2_UI__idleInterface, LV2_UI__parent, LV2_UI__resize, LV2_UI__touch,
    LV2UI_Handle, LV2UI_Idle_Interface, LV2UI_Resize, LV2UI_Touch, LV2UI_Widget,
};
use raw_window_handle::{RawWindowHandle, WindowHandle, XcbWindowHandle};
use std::{
    cell::Cell,
    ffi::{CStr, c_char, c_void},
    num::NonZeroU32,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{null, null_mut},
};
use x11rb::{
    COPY_DEPTH_FROM_PARENT, COPY_FROM_PARENT,
    connection::Connection,
    protocol::xproto::{ConfigureWindowAux, ConnectionExt, CreateWindowAux, WindowClass},
    rust_connection::RustConnection,
};

/// A product editor owned by the host UI thread.
pub trait Editor: 'static {
    /// Reveal the attached child. Return false on failure.
    fn show(&self) -> bool;
    /// Deliver pending gestures and host callbacks from the UI thread.
    fn poll(&self);
    /// Accept and apply an exact size in pixels, or leave the child unchanged.
    fn resize(&self, width: u32, height: u32) -> bool;
}

/// An editor that follows host control-port changes, including when the
/// audio engine is stopped. Only protocol zero (one float) is forwarded.
pub trait Controls: Editor {
    /// Display a finite host value without sending it back to the host.
    fn control(&self, port: u32, value: f32);
}

/// Receive an LV2 UI port event on a widget created by [open].
///
/// # Safety
/// Call on the UI thread with a null or live handle for this exact `E`.
/// A non-null buffer must be readable for the supplied number of bytes.
pub unsafe extern "C" fn port_event<E: Controls>(
    handle: LV2UI_Handle,
    port: u32,
    bytes: u32,
    format: u32,
    buffer: *const c_void,
) {
    if format != 0 || bytes as usize != size_of::<f32>() || buffer.is_null() {
        return;
    }
    // SAFETY: The host borrows the original UI handle and one float for the call.
    let Some(view) = (unsafe { handle.cast::<Widget<E>>().as_ref() }) else {
        return;
    };
    // SAFETY: Protocol zero supplied four bytes, possibly at byte alignment.
    let value = unsafe { buffer.cast::<f32>().read_unaligned() };
    if value.is_finite() {
        let _ = catch_unwind(AssertUnwindSafe(|| view.editor.control(port, value)));
    }
}

struct Widget<E> {
    // Drop the editor before the connection owning its parent.
    editor: E,
    connection: RustConnection,
    id: u32,
    size: Cell<(u32, u32)>,
}

impl<E: Editor> Widget<E> {
    const IDLE: LV2UI_Idle_Interface = LV2UI_Idle_Interface {
        idle: Some(idle::<E>),
    };
    const RESIZE: LV2UI_Resize = LV2UI_Resize {
        handle: null_mut(),
        ui_resize: Some(resize::<E>),
    };

    fn configure(&self, width: u32, height: u32) -> Option<()> {
        if !self.editor.resize(width, height) {
            return None;
        }
        let request = ConfigureWindowAux::new().width(width).height(height);
        let accepted = self
            .connection
            .configure_window(self.id, &request)
            .ok()
            .and_then(|c| c.check().ok())
            .is_some();
        if !accepted {
            let (w, h) = self.size.get();
            self.editor.resize(w, h);
            return None;
        }
        self.size.set((width, height));
        Some(())
    }
}

fn dimension(value: u32) -> Option<u16> {
    u16::try_from(value).ok().filter(|&n| n > 0)
}

/// Create the host's X11 widget and attach its child editor. Return the opaque
/// handle for the same editor type's [extension] and [close] callbacks.
/// Check the product URI and catch panics at the product's instantiate boundary.
///
/// # Safety
/// Call on the UI thread. The feature list must follow [feature] and contain a
/// live X11 parent. Optional touch and resize payloads must have their declared
/// LV2 types and outlive the editor. `out` is null or a writable widget slot.
pub unsafe fn open<E: Editor>(
    features: *const *const LV2_Feature,
    out: *mut LV2UI_Widget,
    width: u32,
    height: u32,
    attach: impl FnOnce(WindowHandle<'_>, Option<LV2UI_Touch>) -> Option<E>,
) -> Option<LV2UI_Handle> {
    if out.is_null() {
        return None;
    }
    let w = dimension(width)?;
    let h = dimension(height)?;
    // SAFETY: The host owns a live XID and typed UI feature records.
    let (parent, touch, resize) = unsafe {
        let parent = feature(features, LV2_UI__parent)? as usize;
        let touch = feature(features, LV2_UI__touch).map(|p| *p.cast::<LV2UI_Touch>());
        let resize = feature(features, LV2_UI__resize).map(|p| *p.cast::<LV2UI_Resize>());
        (u32::try_from(parent).ok()?, touch, resize)
    };
    let (connection, _) = x11rb::connect(None).ok()?;
    let id = connection.generate_id().ok()?;
    connection
        .create_window(
            COPY_DEPTH_FROM_PARENT,
            id,
            parent,
            0,
            0,
            w,
            h,
            0,
            WindowClass::INPUT_OUTPUT,
            COPY_FROM_PARENT,
            &CreateWindowAux::new(),
        )
        .ok()?
        .check()
        .ok()?;
    let raw = RawWindowHandle::Xcb(XcbWindowHandle::new(NonZeroU32::new(id)?));
    // SAFETY: The connection outlives the returned editor, including on failure.
    let editor = attach(unsafe { WindowHandle::borrow_raw(raw) }, touch)?;
    connection.map_window(id).ok()?.check().ok()?;
    if !editor.show() {
        return None;
    }
    if let Some(r) = resize
        && let Some(f) = r.ui_resize
    {
        // SAFETY: The optional host feature remains valid during construction.
        unsafe { f(r.handle, i32::from(w), i32::from(h)) };
    }
    let widget = Box::new(Widget {
        editor,
        connection,
        id,
        size: Cell::new((width, height)),
    });
    // SAFETY: The host supplies a writable slot. X11 widgets are XIDs cast to pointers.
    unsafe { out.write(id as usize as LV2UI_Widget) };
    Some(Box::into_raw(widget).cast())
}

/// Release one LV2 widget and its X11 connection.
///
/// # Safety
/// The handle is null or returned by [open] for this exact `E`. Call once on the
/// UI thread, after all callbacks and before the host discards its parent.
pub unsafe extern "C" fn close<E: Editor>(handle: LV2UI_Handle) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            // SAFETY: The host returns the allocation from open exactly once.
            unsafe { drop(Box::from_raw(handle.cast::<Widget<E>>())) };
        }));
    }
}

unsafe extern "C" fn idle<E: Editor>(handle: LV2UI_Handle) -> i32 {
    // SAFETY: The host supplies the matching open UI on its UI thread.
    let Some(view) = (unsafe { handle.cast::<Widget<E>>().as_ref() }) else {
        return 1;
    };
    catch_unwind(AssertUnwindSafe(|| view.editor.poll())).map_or(1, |()| 0)
}

unsafe extern "C" fn resize<E: Editor>(handle: LV2UI_Handle, width: i32, height: i32) -> i32 {
    // SAFETY: The resize extension receives the UI handle, not the host feature handle.
    let Some(view) = (unsafe { handle.cast::<Widget<E>>().as_ref() }) else {
        return 1;
    };
    let (w, h) = (width as u32, height as u32);
    if dimension(w).is_none() || dimension(h).is_none() {
        return 1;
    }
    catch_unwind(AssertUnwindSafe(|| view.configure(w, h)))
        .ok()
        .flatten()
        .map_or(1, |()| 0)
}

/// Query static LV2 idle and resize tables for a product's UI descriptor.
///
/// # Safety
/// The URI must be null or a live NUL-terminated string. Invoke table callbacks
/// only on the UI thread, with a live handle from [open] for this exact `E`.
pub unsafe extern "C" fn extension<E: Editor>(uri: *const c_char) -> *const c_void {
    if uri.is_null() {
        return null();
    }
    // SAFETY: A non-null host URI is a C string.
    let name = unsafe { CStr::from_ptr(uri) }.to_bytes_with_nul();
    let idle: &'static LV2UI_Idle_Interface = &Widget::<E>::IDLE;
    let resize: &'static LV2UI_Resize = &Widget::<E>::RESIZE;
    if name == LV2_UI__idleInterface {
        std::ptr::from_ref(idle).cast()
    } else if name == LV2_UI__resize {
        std::ptr::from_ref(resize).cast()
    } else {
        null()
    }
}

#[cfg(test)]
mod tests;
