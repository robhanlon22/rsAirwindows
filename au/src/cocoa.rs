//! AUv2 Cocoa view factory. Audio Units gives the factory a public AudioUnit
//! handle, never a pointer to our Plugin. Resolve only registered instances
//! of this binary, and never keep a unit alive just because its view exists.
use super::{Controls, Plugin};
use airwindows_dsp::Metadata;
use airwindows_panel::{Edit, Factory, Feed, Panel, Size, View};
use objc2::{
    ClassType, MainThreadMarker, msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, AnyProtocol, ClassBuilder, NSObject, Sel},
    sel,
};
use objc2_app_kit::NSView;
use objc2_audio_toolbox::{
    self as au, AudioUnit, AudioUnitCocoaViewInfo, AudioUnitEventType, AudioUnitParameter,
};
use objc2_core_foundation::{CFRetained, CFString, CFURL};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use raw_window_handle::{AppKitWindowHandle, RawWindowHandle, WindowHandle};
use std::{
    cell::Cell,
    collections::HashMap,
    ffi::{CStr, CString, OsStr, c_void},
    os::unix::ffi::OsStrExt,
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    ptr::{NonNull, null_mut},
    rc::Rc,
    sync::{Arc, LazyLock, Mutex, OnceLock, Weak, atomic::Ordering::Relaxed},
};

#[derive(Clone)]
struct Binding {
    desc: &'static Metadata,
    editor: Factory,
    controls: Weak<Controls>,
    feed: Option<Arc<Feed>>,
}

static UNITS: LazyLock<Mutex<HashMap<usize, Binding>>> = LazyLock::new(Default::default);
static CLASSES: OnceLock<Option<Classes>> = OnceLock::new();
const SLOT: &CStr = c"_rsConsoleChild";

struct Classes {
    factory: &'static AnyClass,
    view: &'static AnyClass,
}

fn classes() -> Option<&'static Classes> {
    CLASSES
        .get_or_init(|| {
            // Each standalone AU is a distinct image in the same Objective-C
            // runtime. Its classes must never resolve to a different image.
            let suffix = std::ptr::from_ref(&CLASSES).addr();
            let name = |role| CString::new(format!("rsAirwindows{role}_{suffix:x}")).ok();
            let mut view = ClassBuilder::new(&name("View")?, NSView::class())?;
            view.add_ivar::<Cell<*mut c_void>>(SLOT);
            let mut factory = ClassBuilder::new(&name("Factory")?, NSObject::class())?;
            if let Some(proto) = AnyProtocol::get(c"AUCocoaUIBase") {
                factory.add_protocol(proto);
            }
            // SAFETY: Signatures match NSView and the SDK's AUCocoaUIBase
            // (interfaceVersion is unsigned, and the preferred size is by value).
            unsafe {
                view.add_method(sel!(dealloc), destroy as unsafe extern "C-unwind" fn(_, _));
                view.add_method(
                    sel!(setFrameSize:),
                    resize as unsafe extern "C-unwind" fn(_, _, _),
                );
                factory.add_method(
                    sel!(interfaceVersion),
                    version as extern "C-unwind" fn(_, _) -> _,
                );
                factory.add_method(
                    sel!(description),
                    description as extern "C-unwind" fn(_, _) -> _,
                );
                factory.add_method(
                    sel!(uiViewForAudioUnit:withSize:),
                    create as extern "C-unwind" fn(_, _, _, _) -> _,
                );
            }
            Some(Classes {
                view: view.register(),
                factory: factory.register(),
            })
        })
        .as_ref()
}

fn bundle_url() -> Option<CFRetained<CFURL>> {
    let mut location = std::mem::MaybeUninit::<libc::Dl_info>::uninit();
    // SAFETY: dladdr receives an address in this image and a writable
    // Dl_info. Its name remains valid for the lifetime of the loaded image.
    let path = unsafe {
        if libc::dladdr(std::ptr::from_ref(&CLASSES).cast(), location.as_mut_ptr()) == 0 {
            return None;
        }
        let name = location.assume_init().dli_fname;
        if name.is_null() {
            return None;
        }
        Path::new(OsStr::from_bytes(CStr::from_ptr(name).to_bytes()))
    };
    let root = path
        .ancestors()
        .find(|p| p.extension() == Some(OsStr::new("component")))?;
    let bytes = root.as_os_str().as_bytes();
    // SAFETY: Core Foundation copies exactly the supplied slice.
    unsafe {
        CFURL::from_file_system_representation(None, bytes.as_ptr(), bytes.len() as isize, true)
    }
}

pub(super) fn info(unit: &Plugin) -> Option<AudioUnitCocoaViewInfo> {
    if unit.instance.is_null() {
        return None;
    }
    let url = bundle_url()?;
    let name = CFString::from_str(classes()?.factory.name().to_str().ok()?);
    let binding = Binding {
        desc: &unit.desc.metadata,
        editor: unit.editor?,
        controls: Arc::downgrade(&unit.controls),
        feed: unit.feed.clone(),
    };
    UNITS.lock().ok()?.insert(unit.instance.addr(), binding);
    // Both references are +1, as required by kAudioUnitProperty_CocoaUI.
    Some(AudioUnitCocoaViewInfo {
        mCocoaAUViewBundleLocation: CFRetained::into_raw(url),
        mCocoaAUViewClass: [CFRetained::into_raw(name)],
    })
}

pub(super) fn detach(unit: AudioUnit) {
    if let Ok(mut units) = UNITS.lock() {
        units.remove(&unit.addr());
    }
}

extern "C-unwind" fn version(_: &AnyObject, _: Sel) -> u32 {
    0
}

extern "C-unwind" fn description(_: &AnyObject, _: Sel) -> *mut NSString {
    Retained::autorelease_return(NSString::from_str("rsAirwindows"))
}

extern "C-unwind" fn create(
    _: &AnyObject,
    _: Sel,
    unit: AudioUnit,
    preferred: NSSize,
) -> *mut NSView {
    catch_unwind(AssertUnwindSafe(|| make_view(unit, preferred)))
        .ok()
        .flatten()
        .map_or(null_mut(), Retained::autorelease_return)
}

struct Child {
    view: Box<dyn View>,
    natural: Size,
}

fn slot(object: &AnyObject) -> Option<&Cell<*mut c_void>> {
    let ivar = classes()?.view.instance_variable(SLOT)?;
    // SAFETY: Only used with the subclass above, which declares precisely
    // this Cell. The runtime initializes it to null before initWithFrame.
    Some(unsafe { ivar.load(object) })
}

fn make_view(unit: AudioUnit, preferred: NSSize) -> Option<Retained<NSView>> {
    let main = MainThreadMarker::new()?;
    let Binding {
        desc,
        editor,
        controls,
        feed,
    } = UNITS.lock().ok()?.get(&unit.addr())?.clone();
    let natural = (editor.size)(desc);
    let fitted = airwindows_au_core::opening_size(
        main,
        NSSize::new(natural.width.into(), natural.height.into()),
        preferred,
        None,
    );
    let size = natural.fit(Size {
        width: fitted.width as u32,
        height: fitted.height as u32,
    });
    let frame = NSRect::new(
        NSPoint::new(0., 0.),
        NSSize::new(f64::from(size.width), f64::from(size.height)),
    );
    let class = classes()?.view;
    // SAFETY: The dynamically registered class inherits NSView's initWithFrame.
    // The retained local owns the parent until it is returned autoreleased.
    let parent: Retained<NSView> = unsafe { msg_send![msg_send![class,alloc],initWithFrame:frame] };
    let handle = AppKitWindowHandle::new(NonNull::from(&*parent).cast());
    // SAFETY: The child is destroyed in this parent's dealloc before
    // calling through to NSView, on the AppKit main thread.
    let handle = unsafe { WindowHandle::borrow_raw(RawWindowHandle::AppKit(handle)) };
    let read = Weak::clone(&controls);
    let panel = Panel {
        desc,
        reader: Feed::subscribe(feed.as_ref()),
        value: Box::new(move |i| {
            read.upgrade().map_or(desc.params[i].default, |c| {
                f32::from_bits(c.current().params[i].load(Relaxed))
            })
        }),
    };
    let notify = Rc::new(move |edit| {
        if edit != Edit::Poll && controls.strong_count() > 0 {
            send(unit, desc, edit);
        }
    });
    let view = (editor.open)(handle, size, panel, notify)?;
    if !view.visible(true) {
        return None;
    }
    slot(&parent)?.set(Box::into_raw(Box::new(Child { view, natural })).cast());
    Some(parent)
}

unsafe extern "C-unwind" fn resize(object: &AnyObject, _: Sel, size: NSSize) {
    // SAFETY: This override is only installed on our NSView subclass.
    unsafe {
        let _: () = msg_send![super(object,NSView::class()),setFrameSize:size];
    }
    if let Some(p) = slot(object).and_then(|s| NonNull::new(s.get().cast::<Child>())) {
        // SAFETY: The view retains the child until dealloc, and the host
        // serializes AppKit callbacks on this thread.
        let child = unsafe { p.as_ref() };
        let size = child.natural.fit(Size {
            width: size.width as u32,
            height: size.height as u32,
        });
        child.view.resize(size);
    }
}

unsafe extern "C-unwind" fn destroy(object: &AnyObject, _: Sel) {
    if let Some(p) = slot(object).and_then(|s| NonNull::new(s.replace(null_mut()).cast::<Child>()))
    {
        // SAFETY: Take the unique Box allocated by make_view exactly once.
        drop(unsafe { Box::from_raw(p.as_ptr()) });
    }
    // SAFETY: End the subclass's dealloc by calling its immediate superclass.
    unsafe {
        let _: () = msg_send![super(object, NSView::class()), dealloc];
    }
}

// The generated bindings omit the anonymous union in AudioUnitEvent.
// Its two alternatives are AudioUnitParameter and AudioUnitProperty,
// identical in size and alignment. We send only parameter events.
#[repr(C)]
struct ParameterEvent {
    kind: AudioUnitEventType,
    parameter: AudioUnitParameter,
}

unsafe extern "C-unwind" {
    fn AUEventListenerNotify(
        listener: *mut c_void,
        sender: *mut c_void,
        event: *const ParameterEvent,
    ) -> i32;
}

fn send(unit: AudioUnit, desc: &Metadata, edit: Edit) {
    let (index, kind) = match edit {
        Edit::Begin(i) => (i, AudioUnitEventType::BeginParameterChangeGesture),
        Edit::End(i) => (i, AudioUnitEventType::EndParameterChangeGesture),
        Edit::Set(i, _) => (i, AudioUnitEventType::ParameterValueChange),
        _ => return,
    };
    if index >= desc.params.len() {
        return;
    }
    let mut parameter = AudioUnitParameter {
        mAudioUnit: unit,
        mParameterID: index as u32,
        mScope: au::kAudioUnitScope_Global,
        mElement: 0,
    };
    // SAFETY: The editor belongs to this live AudioUnit on the main thread.
    // The stack parameter or gesture remains valid through the synchronous
    // SDK call. AUParameterSet notifies all listeners of the new value.
    unsafe {
        if let Edit::Set(_, x) = edit {
            let value = desc.menu(index).map_or(x, |m| m.index(x) as f32);
            au::AUParameterSet(
                null_mut(),
                null_mut(),
                NonNull::from(&mut parameter),
                value,
                0,
            );
        } else {
            let event = ParameterEvent { kind, parameter };
            AUEventListenerNotify(null_mut(), null_mut(), &raw const event);
        }
    }
}
