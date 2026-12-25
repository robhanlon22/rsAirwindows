//! The host can query the processor synchronously from restartComponent,
//! before it has sent a parameter queue. Exercise that order on a fresh pair.
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_void};
use std::ptr::{null, null_mut};
use std::rc::Rc;

use airwindows_dsp::Metadata;
use vst3::Steinberg::Vst::{
    IAttributeList, IAttributeList_::AttrID, IAttributeListTrait, IAudioProcessor,
    IAudioProcessorTrait, IComponent, IComponentHandler, IComponentHandlerTrait, IConnectionPoint,
    IConnectionPointTrait, IEditController, IEditControllerTrait, IHostApplication,
    IHostApplicationTrait, IMessage, IMessage_iid, IMessageTrait, RestartFlags_::kLatencyChanged,
    String128, TChar,
};
use vst3::Steinberg::{
    FIDString, IPluginBaseTrait, IPluginFactory, TUID, kInvalidArgument, kNotImplemented,
    kResultFalse, kResultOk, tresult,
};
use vst3::{Class, ComPtr, ComWrapper};

#[cfg(all(target_os = "macos", feature = "editor-checks"))]
pub(crate) mod editor;

use super::{class_ids, create};

pub(super) fn check(factory: &ComPtr<IPluginFactory>, desc: &Metadata, index: usize) {
    let [audio, edit] = class_ids(desc);
    let component = create::<IComponent>(factory, &audio);
    let other = create::<IComponent>(factory, &audio);
    let controller = create::<IEditController>(factory, &edit);
    let host = ComWrapper::new(Host {
        processor: component.cast().expect("processor"),
        observed: RefCell::default(),
        edits: RefCell::default(),
        readings: Rc::default(),
    });
    let context = host.as_com_ref::<IHostApplication>().expect("host");
    let handler = host.as_com_ref::<IComponentHandler>().expect("handler");
    let context = context.as_ptr().cast();
    // SAFETY: All COM pointers and the host stay live through disconnection
    // and termination. All calls and notifications run on this thread.
    unsafe {
        assert_eq!(component.initialize(context), kResultOk);
        assert_eq!(controller.initialize(context), kResultOk);
        assert_eq!(other.initialize(context), kResultOk);
        let sibling = other.cast::<IAudioProcessor>().expect("second processor");
        let processor = component
            .cast::<IConnectionPoint>()
            .expect("processor link");
        let editor = controller
            .cast::<IConnectionPoint>()
            .expect("controller link");
        assert_eq!(processor.connect(editor.as_ptr()), kResultOk);
        assert_eq!(editor.connect(processor.as_ptr()), kResultOk);
        assert_eq!(controller.setComponentHandler(handler.as_ptr()), kResultOk);

        let default = f64::from(desc.params[index].default);
        let nominal = desc.latency_at(44_100.0);
        assert_eq!(host.processor.getLatencySamples(), nominal);
        let steps = desc.menu_steps(index);
        let initial = desc.menu_index(index, default).expect("setup menu");
        let choices = (0..=steps)
            .filter(|&step| step != initial)
            .map(|step| desc.menu_value(index, step).expect("setup menu choice"));
        for value in choices.chain([default]) {
            let latency = desc.configured_latency(44_100.0, |_| value as f32);
            assert_eq!(
                controller.setParamNormalized(index as u32, value),
                kResultOk
            );
            assert_eq!(host.observed.take(), [(kLatencyChanged, latency)]);
            assert_eq!(host.processor.getLatencySamples(), latency);
            assert_eq!(sibling.getLatencySamples(), nominal);
        }
        assert_eq!(editor.disconnect(processor.as_ptr()), kResultOk);
        assert_eq!(processor.disconnect(editor.as_ptr()), kResultOk);

        // A peer rejecting the message must leave the editor and the host
        // on the old setting. The controller itself rejects incoming messages.
        assert_eq!(editor.connect(editor.as_ptr()), kResultOk);
        let rejected = if initial == 0 { 1.0 } else { 0.0 };
        assert_eq!(
            controller.setParamNormalized(index as u32, rejected),
            kResultFalse
        );
        assert_eq!(
            controller.getParamNormalized(index as u32),
            initial as f64 / steps as f64
        );
        assert!(host.observed.take().is_empty());
        assert_eq!(editor.disconnect(editor.as_ptr()), kResultOk);
        assert_eq!(controller.setComponentHandler(null_mut()), kResultOk);
        assert_eq!(controller.terminate(), kResultOk);
        assert_eq!(component.terminate(), kResultOk);
        assert_eq!(other.terminate(), kResultOk);
    }
}

#[derive(Debug, PartialEq)]
enum Edit {
    Begin(u32),
    Value(u32, f64),
    End(u32),
}

struct Host {
    edits: RefCell<Vec<Edit>>,
    readings: Rc<std::cell::Cell<usize>>,
    processor: ComPtr<IAudioProcessor>,
    observed: RefCell<Vec<(i32, u32)>>,
}

impl Class for Host {
    type Interfaces = (IHostApplication, IComponentHandler);
}

impl IComponentHandlerTrait for Host {
    unsafe fn beginEdit(&self, id: u32) -> tresult {
        self.edits.borrow_mut().push(Edit::Begin(id));
        kResultOk
    }
    unsafe fn performEdit(&self, id: u32, value: f64) -> tresult {
        self.edits.borrow_mut().push(Edit::Value(id, value));
        kResultOk
    }
    unsafe fn endEdit(&self, id: u32) -> tresult {
        self.edits.borrow_mut().push(Edit::End(id));
        kResultOk
    }
    unsafe fn restartComponent(&self, flags: i32) -> tresult {
        // SAFETY: The host holds the initialized processor during the edit.
        let latency = unsafe { self.processor.getLatencySamples() };
        self.observed.borrow_mut().push((flags, latency));
        kResultOk
    }
}

impl IHostApplicationTrait for Host {
    unsafe fn getName(&self, _: *mut String128) -> tresult {
        kNotImplemented
    }
    unsafe fn createInstance(
        &self,
        cid: *mut TUID,
        iid: *mut TUID,
        obj: *mut *mut c_void,
    ) -> tresult {
        if cid.is_null() || iid.is_null() || obj.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: The caller supplies two 16-byte IDs and a writable pointer.
        // Transfer one reference only for the requested message interface.
        unsafe {
            obj.write(null_mut());
            if *cid != IMessage_iid || *iid != IMessage_iid {
                return kNotImplemented;
            }
            let message = ComWrapper::new(Message {
                id: OnceCell::new(),
                attributes: ComWrapper::new(Attributes {
                    values: RefCell::default(),
                    readings: Rc::clone(&self.readings),
                })
                .to_com_ptr()
                .expect("attributes"),
            })
            .to_com_ptr::<IMessage>()
            .expect("message");
            obj.write(message.into_raw().cast());
        }
        kResultOk
    }
}

// Messages own their ID and attributes for the entire synchronous exchange.
struct Message {
    id: OnceCell<CString>,
    attributes: ComPtr<IAttributeList>,
}

impl Class for Message {
    type Interfaces = (IMessage,);
}

impl IMessageTrait for Message {
    unsafe fn getMessageID(&self) -> FIDString {
        self.id.get().map_or(null(), |id| id.as_ptr())
    }
    unsafe fn setMessageID(&self, id: FIDString) {
        if !id.is_null() {
            // SAFETY: VST3 supplies a NUL-terminated ID for this call.
            let _ = self.id.set(unsafe { CStr::from_ptr(id) }.to_owned());
        }
    }
    unsafe fn getAttributes(&self) -> *mut IAttributeList {
        self.attributes.as_ptr()
    }
}

struct Attributes {
    values: RefCell<HashMap<CString, f64>>,
    readings: Rc<std::cell::Cell<usize>>,
}

impl Class for Attributes {
    type Interfaces = (IAttributeList,);
}

impl IAttributeListTrait for Attributes {
    unsafe fn setFloat(&self, id: AttrID, value: f64) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: The provided attribute name is NUL-terminated.
        let name = unsafe { CStr::from_ptr(id) }.to_owned();
        self.values.borrow_mut().insert(name, value);
        kResultOk
    }
    unsafe fn getFloat(&self, id: AttrID, value: *mut f64) -> tresult {
        if id.is_null() || value.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: VST3 supplies a NUL-terminated attribute name for this call.
        let name = unsafe { CStr::from_ptr(id) };
        let Some(v) = self.values.borrow().get(name).copied() else {
            return kInvalidArgument;
        };
        // Count a completed meter read at the last field.
        if name == c"d" && self.values.borrow().len() == 12 {
            self.readings.set(self.readings.get() + 1);
        }
        // SAFETY: The nonnull output holds one double.
        unsafe {
            value.write(v);
        }
        kResultOk
    }
    unsafe fn setInt(&self, _: AttrID, _: i64) -> tresult {
        kNotImplemented
    }
    unsafe fn getInt(&self, _: AttrID, _: *mut i64) -> tresult {
        kNotImplemented
    }
    unsafe fn setString(&self, _: AttrID, _: *const TChar) -> tresult {
        kNotImplemented
    }
    unsafe fn getString(&self, _: AttrID, _: *mut TChar, _: u32) -> tresult {
        kNotImplemented
    }
    unsafe fn setBinary(&self, _: AttrID, _: *const c_void, _: u32) -> tresult {
        kNotImplemented
    }
    unsafe fn getBinary(&self, _: AttrID, _: *mut *const c_void, _: *mut u32) -> tresult {
        kNotImplemented
    }
}
