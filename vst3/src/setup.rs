//! Publish a setup change on the UI thread before asking the host to
//! re-read latency. The normal parameter queue can arrive after that query.

pub(super) mod meter;
use std::ffi::CStr;
use std::ptr;

use atomic_refcell::AtomicRefCell;
use vst3::Steinberg::Vst::{
    IAttributeList, IAttributeListTrait, IComponentHandler, IComponentHandlerTrait,
    IConnectionPoint, IConnectionPointTrait, IHostApplication, IHostApplicationTrait, IMessage,
    IMessage_iid, IMessageTrait, RestartFlags_::kLatencyChanged,
};
use vst3::Steinberg::{kInvalidArgument, kResultFalse, kResultOk, tresult};
use vst3::{ComPtr, ComRef};

use crate::state::State;

const SETUP: &CStr = c"rsAirwindows.setup";
const VALUE: &CStr = c"normalized";

#[derive(Default)]
pub(super) struct Connection {
    host: AtomicRefCell<Option<ComPtr<IHostApplication>>>,
    processor: AtomicRefCell<Option<ComPtr<IConnectionPoint>>>,
    handler: AtomicRefCell<Option<ComPtr<IComponentHandler>>>,
}

impl Connection {
    pub(super) fn initialize(&self, host: Option<ComPtr<IHostApplication>>) {
        let previous = std::mem::replace(&mut *self.host.borrow_mut(), host);
        drop(previous);
    }

    pub(super) fn set_handler(&self, handler: Option<ComPtr<IComponentHandler>>) {
        let previous = std::mem::replace(&mut *self.handler.borrow_mut(), handler);
        drop(previous);
    }

    pub(super) fn connect(&self, processor: ComPtr<IConnectionPoint>) -> tresult {
        let mut slot = self.processor.borrow_mut();
        if slot.is_some() {
            return kResultFalse;
        }
        *slot = Some(processor);
        kResultOk
    }

    pub(super) fn disconnect(&self, other: *mut IConnectionPoint) -> tresult {
        let mut slot = self.processor.borrow_mut();
        if slot.as_ref().is_none_or(|p| p.as_ptr() != other) {
            return kResultFalse;
        }
        let previous = slot.take();
        drop(slot);
        drop(previous);
        kResultOk
    }

    pub(super) fn terminate(&self) {
        let processor = self.processor.borrow_mut().take();
        self.set_handler(None);
        self.initialize(None);
        drop(processor);
    }

    pub(super) fn publish(&self, value: f32) -> bool {
        // Release all borrows before making reentrant host calls. Hosts
        // without a connection can still supply a parameter-only flush.
        self.send(SETUP, |attributes| {
            // SAFETY: The message owns this attribute list throughout the call.
            unsafe { attributes.setFloat(VALUE.as_ptr(), f64::from(value)) == kResultOk }
        })
    }

    fn send(&self, id: &CStr, fill: impl FnOnce(ComRef<'_, IAttributeList>) -> bool) -> bool {
        let host = self.host.borrow().clone();
        let processor = self.processor.borrow().clone();
        match (host, processor) {
            (Some(host), Some(processor)) => send(&host, &processor, id, fill),
            _ => false,
        }
    }

    pub(super) fn edit(&self, state: &State, edit: airwindows_panel::Edit) {
        use airwindows_panel::Edit;
        let handler = self.handler.borrow().clone();
        // SAFETY: The controller retains the interface during each synchronous
        // main-thread callback. Release every cell borrow before entering the host.
        unsafe {
            match edit {
                Edit::Begin(id) => {
                    if let Some(h) = handler {
                        h.beginEdit(id as u32);
                    }
                }
                Edit::End(id) => {
                    if let Some(h) = handler {
                        h.endEdit(id as u32);
                    }
                }
                Edit::Set(id, value) => {
                    let normalized = crate::state::from_kernel(state.desc, id, f64::from(value));
                    if state.set(id as u32, normalized) == kResultOk
                        && let Some(h) = handler
                    {
                        h.performEdit(id as u32, normalized);
                    }
                }
                _ => (),
            }
        }
    }

    pub(super) fn restart(&self) {
        let handler = self.handler.borrow().clone();
        if let Some(handler) = handler {
            // SAFETY: We own a live COM reference throughout the callback.
            unsafe { handler.restartComponent(kLatencyChanged) };
        }
    }
}

fn send(
    host: &ComPtr<IHostApplication>,
    processor: &ComPtr<IConnectionPoint>,
    id: &CStr,
    fill: impl FnOnce(ComRef<'_, IAttributeList>) -> bool,
) -> bool {
    let mut class = IMessage_iid;
    let mut iid = IMessage_iid;
    let mut raw = ptr::null_mut();
    // SAFETY: The two IDs and output slot are live. Successful creation
    // transfers a reference to an IMessage with its own attribute list.
    unsafe {
        if host.createInstance(&raw mut class, &raw mut iid, &raw mut raw) != kResultOk {
            return false;
        }
        let Some(message) = ComPtr::<IMessage>::from_raw(raw.cast()) else {
            return false;
        };
        message.setMessageID(id.as_ptr());
        let Some(attributes) = ComRef::from_raw(message.getAttributes()) else {
            return false;
        };
        fill(attributes) && processor.notify(message.as_ptr()) == kResultOk
    }
}

pub(super) fn receive(state: &State, message: ComRef<'_, IMessage>) -> tresult {
    let mut value = 0.0;
    // SAFETY: IMessage owns its NUL-terminated ID and attributes during
    // notify. The output slot is writable for one double.
    unsafe {
        let id = message.getMessageID();
        if id.is_null() || CStr::from_ptr(id) != SETUP {
            return kResultFalse;
        }
        let Some(attributes) = ComRef::from_raw(message.getAttributes()) else {
            return kInvalidArgument;
        };
        if attributes.getFloat(VALUE.as_ptr(), &raw mut value) != kResultOk {
            return kInvalidArgument;
        }
    }
    state.receive_setup(value)
}
