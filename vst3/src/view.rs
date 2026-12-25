//! VST3 views belong to the edit controller. Even when the host separates
//! processor and controller, controls use the regular automation interfaces.
#[cfg(target_os = "linux")]
mod timer;

use crate::{setup::Connection, state::State};
use airwindows_panel::{Edit, Factory, Feed, Panel, Size, View};
use raw_window_handle::{RawWindowHandle, WindowHandle};
use std::{
    cell::{Cell, RefCell},
    ffi::{CStr, c_void},
    ptr,
    rc::Rc,
    sync::Arc,
};
use vst3::{
    Class, ComPtr, ComRef, ComWrapper,
    Steinberg::{
        FIDString, IPlugFrame, IPlugView, IPlugViewTrait, TBool, ViewRect, kInvalidArgument,
        kResultFalse, kResultOk, tresult,
    },
};

#[cfg(target_os = "macos")]
const PLATFORM: &CStr = c"NSView";
#[cfg(target_os = "windows")]
const PLATFORM: &CStr = c"HWND";
#[cfg(target_os = "linux")]
const PLATFORM: &CStr = c"X11EmbedWindowID";

struct Editor {
    factory: Factory,
    state: Arc<State>,
    connection: Rc<Connection>,
    feed: Option<Arc<Feed>>,
    size: Cell<Size>,
    child: RefCell<Option<Rc<dyn View>>>,
    frame: RefCell<Option<ComPtr<IPlugFrame>>>,
    #[cfg(target_os = "linux")]
    timer: RefCell<Option<timer::Timer>>,
}

pub(super) fn create(
    factory: Factory,
    state: Arc<State>,
    connection: Rc<Connection>,
    feed: Option<Arc<Feed>>,
) -> *mut IPlugView {
    let size = Cell::new((factory.size)(state.desc));
    ComWrapper::new(Editor {
        factory,
        state,
        connection,
        feed,
        size,
        child: RefCell::default(),
        frame: RefCell::default(),
        #[cfg(target_os = "linux")]
        timer: RefCell::default(),
    })
    .to_com_ptr::<IPlugView>()
    .map_or(ptr::null_mut(), ComPtr::into_raw)
}

fn dimensions(r: ViewRect) -> Option<Size> {
    let width = r.right.checked_sub(r.left)?.try_into().ok()?;
    let height = r.bottom.checked_sub(r.top)?.try_into().ok()?;
    Some(Size { width, height })
}

impl Editor {
    fn on_close(&self) {
        #[cfg(target_os = "linux")]
        drop(self.timer.take());
        let child = self.child.take();
        if child.is_some() {
            drop(child);
            if self.feed.as_ref().is_some_and(|f| !f.observed()) {
                self.connection.poll_meter(false);
            }
        }
    }

    fn attach(&self, parent: WindowHandle<'_>) -> Option<()> {
        let read = Arc::clone(&self.state);
        let state = Arc::clone(&self.state);
        let connection = Rc::clone(&self.connection);
        let metered = self.feed.is_some();
        let panel = Panel {
            desc: state.desc,
            value: Box::new(move |i| read.get(i as u32)),
            reader: Feed::subscribe(self.feed.as_ref()),
        };
        let notify = Rc::new(move |edit| match edit {
            Edit::Poll if metered => connection.poll_meter(true),
            _ => connection.edit(&state, edit),
        });
        let child: Rc<dyn View> =
            Rc::from((self.factory.open)(parent, self.size.get(), panel, notify)?);
        #[cfg(target_os = "linux")]
        let timer = {
            let frame = self.frame.borrow().clone()?;
            timer::Timer::start(&frame, &child)?
        };
        if !child.visible(true) {
            return None;
        }
        self.child.replace(Some(child));
        #[cfg(target_os = "linux")]
        self.timer.replace(Some(timer));
        if metered {
            self.connection.poll_meter(true);
        }
        Some(())
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.on_close();
    }
}

impl Class for Editor {
    #[cfg(target_os = "macos")]
    type Interfaces = (IPlugView,);
    #[cfg(not(target_os = "macos"))]
    type Interfaces = (IPlugView, vst3::Steinberg::IPlugViewContentScaleSupport);
}

#[cfg(not(target_os = "macos"))]
impl vst3::Steinberg::IPlugViewContentScaleSupportTrait for Editor {
    unsafe fn setContentScaleFactor(&self, factor: f32) -> tresult {
        if !(0.75..=4.).contains(&factor) {
            return kInvalidArgument;
        }
        let size = (self.factory.size)(self.state.desc).scaled(f64::from(factor));
        let child = self.child.borrow().clone();
        if child.is_some_and(|c| !c.resize(size)) {
            return kResultFalse;
        }
        self.size.set(size);
        kResultOk
    }
}

impl IPlugViewTrait for Editor {
    unsafe fn isPlatformTypeSupported(&self, kind: FIDString) -> tresult {
        // SAFETY: The host supplies a NUL-terminated platform identifier.
        if !kind.is_null() && unsafe { CStr::from_ptr(kind) } == PLATFORM {
            kResultOk
        } else {
            kResultFalse
        }
    }

    unsafe fn attached(&self, parent: *mut c_void, kind: FIDString) -> tresult {
        if parent.is_null() || self.child.borrow().is_some() {
            return kInvalidArgument;
        }
        // SAFETY: The identifier is live throughout attached.
        if unsafe { self.isPlatformTypeSupported(kind) } != kResultOk {
            return kResultFalse;
        }
        #[cfg(target_os = "macos")]
        let handle = RawWindowHandle::AppKit(raw_window_handle::AppKitWindowHandle::new(
            ptr::NonNull::new(parent).expect("nonnull parent"),
        ));
        #[cfg(target_os = "windows")]
        let handle = RawWindowHandle::Win32(raw_window_handle::Win32WindowHandle::new(
            std::num::NonZeroIsize::new(parent as isize).expect("nonnull parent"),
        ));
        #[cfg(target_os = "linux")]
        let handle = RawWindowHandle::Xlib(raw_window_handle::XlibWindowHandle::new(
            parent as usize as _,
        ));
        // SAFETY: VST3 keeps the platform-specific parent alive until
        // removed. The child is closed synchronously before removed returns.
        let parent = unsafe { WindowHandle::borrow_raw(handle) };
        self.attach(parent).map_or(kResultFalse, |()| kResultOk)
    }

    unsafe fn removed(&self) -> tresult {
        self.on_close();
        kResultOk
    }

    unsafe fn setFrame(&self, frame: *mut IPlugFrame) -> tresult {
        // SAFETY: VST3 supplies a live frame or null for detachment.
        let frame = unsafe { ComRef::from_raw(frame) }.map(|f| f.to_com_ptr());
        let old = self.frame.replace(frame);
        drop(old);
        kResultOk
    }

    unsafe fn getSize(&self, out: *mut ViewRect) -> tresult {
        let Size { width, height } = self.size.get();
        if out.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: The non-null output is writable for one ViewRect.
        unsafe {
            out.write(ViewRect {
                left: 0,
                top: 0,
                right: width as i32,
                bottom: height as i32,
            });
        }
        kResultOk
    }

    unsafe fn checkSizeConstraint(&self, rect: *mut ViewRect) -> tresult {
        // SAFETY: VST3 supplies one mutable rectangle for negotiation.
        let Some(r) = (unsafe { rect.as_mut() }) else {
            return kInvalidArgument;
        };
        let Some(request) = dimensions(*r) else {
            return kInvalidArgument;
        };
        let size = (self.factory.size)(self.state.desc).fit(request);
        let Some(right) = r.left.checked_add(size.width as i32) else {
            return kInvalidArgument;
        };
        let Some(bottom) = r.top.checked_add(size.height as i32) else {
            return kInvalidArgument;
        };
        r.right = right;
        r.bottom = bottom;
        kResultOk
    }

    unsafe fn onSize(&self, rect: *mut ViewRect) -> tresult {
        // SAFETY: The host supplies a live rectangle for this call.
        let Some(size) = (unsafe { rect.as_ref() }).copied().and_then(dimensions) else {
            return kInvalidArgument;
        };
        let constrained = (self.factory.size)(self.state.desc).fit(size);
        if constrained.width.abs_diff(size.width) > 1
            || constrained.height.abs_diff(size.height) > 1
        {
            return kResultFalse;
        }
        let child = self.child.borrow().clone();
        if child.is_some_and(|c| !c.resize(size)) {
            return kResultFalse;
        }
        self.size.set(size);
        kResultOk
    }

    unsafe fn canResize(&self) -> tresult {
        kResultOk
    }
    unsafe fn onFocus(&self, _: TBool) -> tresult {
        kResultFalse
    }
    unsafe fn onWheel(&self, _: f32) -> tresult {
        kResultFalse
    }
    unsafe fn onKeyDown(&self, _: u16, _: i16, _: i16) -> tresult {
        kResultFalse
    }
    unsafe fn onKeyUp(&self, _: u16, _: i16, _: i16) -> tresult {
        kResultFalse
    }
}
