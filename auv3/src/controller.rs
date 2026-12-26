//! The extension controller can be loaded before its factory is called.
//! Only the AppKit thread attaches, lays out and releases views.
use crate::{find, parameters, session::Session, unit};
use airwindows_auv3_core::fail;
use airwindows_panel::{Feed, Panel, Size, View};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::{Allocated, Retained, Weak},
    sel,
};
use objc2_app_kit::{NSTextField, NSView};
use objc2_audio_toolbox::{self as au, AUAudioUnit, AUAudioUnitFactory, AudioComponentDescription};
use objc2_core_audio_kit::{AUGenericViewController, AUViewController};
use objc2_foundation::{
    NSBundle, NSError, NSExtensionRequestHandling, NSObjectProtocol, NSPoint, NSRect, NSSize,
    NSString,
};
use raw_window_handle::{AppKitWindowHandle, WindowHandle};
use std::{
    cell::{Cell, RefCell},
    ptr::NonNull,
    rc::Rc,
    sync::{Arc, OnceLock},
};

enum Editor {
    Console(Box<dyn View>),
    Standard(Retained<AUGenericViewController>),
    Fixed(Retained<NSView>),
}

#[derive(Default)]
pub(super) struct State {
    unit: OnceLock<Retained<unit::Unit>>,
    visible: Cell<bool>,
    attaching: Cell<bool>,
    editor: RefCell<Option<Editor>>,
}

define_class!(
    // SAFETY: AppKit owns this view controller. OnceLock publishes one unit
    // for the instance. The main thread owns all remaining view state.
    #[unsafe(super = AUViewController)]
    #[name = "RSAirwindowsSuiteViewController"]
    #[ivars = State]
    pub(super) struct Controller;

    // SAFETY: Inherited from the superclass.
    unsafe impl NSObjectProtocol for Controller {}
    // SAFETY: AUViewController already implements extension request handling.
    unsafe impl NSExtensionRequestHandling for Controller {}

    // SAFETY: The factory creates only matching components and retains one
    // instance. The nullable error slot follows AUAudioUnitFactory's contract.
    unsafe impl AUAudioUnitFactory for Controller {
        #[unsafe(method_id(createAudioUnitWithComponentDescription:error:))]
        fn create(&self, id: AudioComponentDescription, error: *mut *mut NSError) -> Option<Retained<AUAudioUnit>> {
            // SAFETY: The factory receives the host description and optional error slot.
            unsafe { self.make_unit(id, error) }
        }
    }

    impl Controller {
        #[unsafe(method_id(initWithNibName:bundle:))]
        fn initialize(this: Allocated<Self>, name: Option<&NSString>, bundle: Option<&NSBundle>) -> Retained<Self> {
            let this = this.set_ivars(State::default());
            // SAFETY: Forward the designated initializer of this new instance.
            unsafe { msg_send![super(this), initWithNibName: name, bundle: bundle] }
        }

        #[unsafe(method(loadView))]
        fn load(&self) {
            let size = self.natural_size();
            let view = NSView::initWithFrame(NSView::alloc(self.mtm()), NSRect::new(NSPoint::ZERO, size));
            view.setTranslatesAutoresizingMaskIntoConstraints(false);
            view.widthAnchor().constraintGreaterThanOrEqualToConstant(300.).setActive(true);
            view.heightAnchor().constraintGreaterThanOrEqualToConstant(150.).setActive(true);
            self.setView(&view);
            self.setPreferredContentSize(size);
        }

        #[unsafe(method(viewDidAppear))]
        fn appear(&self) {
            // SAFETY: Forward this AppKit lifecycle event to the superclass.
            let () = unsafe { msg_send![super(self), viewDidAppear] };
            self.ivars().visible.set(true);
            self.attach();
        }

        #[unsafe(method(rsAttachProcessor))]
        fn attach_processor(&self) { self.attach(); }

        #[unsafe(method(viewDidLayout))]
        fn layout(&self) {
            // SAFETY: Forward this AppKit lifecycle event to the superclass.
            let () = unsafe { msg_send![super(self), viewDidLayout] };
            let size = self.view().bounds().size;
            match self.ivars().editor.borrow().as_ref() {
                Some(Editor::Console(child)) => { child.resize(native_size(size)); }
                Some(Editor::Standard(child)) => child.view().setFrameSize(size),
                Some(Editor::Fixed(view)) => view.setFrameSize(size),
                None => {}
            }
        }

        #[unsafe(method(viewWillDisappear))]
        fn disappear(&self) {
            let state = self.ivars();
            state.visible.set(false);
            match state.editor.take() {
                Some(Editor::Standard(child)) => {
                    child.view().removeFromSuperview();
                    child.removeFromParentViewController();
                }
                Some(Editor::Fixed(view)) => view.removeFromSuperview(),
                _ => {}
            }
            // SAFETY: Release the child before forwarding the event.
            let () = unsafe { msg_send![super(self), viewWillDisappear] };
        }
    }
);

fn native_size(size: NSSize) -> Size {
    Size {
        width: (size.width.round() as u32).max(1),
        height: (size.height.round() as u32).max(1),
    }
}

impl Controller {
    unsafe fn make_unit(
        &self,
        id: AudioComponentDescription,
        error: *mut *mut NSError,
    ) -> Option<Retained<AUAudioUnit>> {
        let Some(desc) = find(id) else {
            // SAFETY: Borrow the optional host error slot only for this call.
            unsafe { fail(error, au::kAudioUnitErr_InvalidPropertyValue) };
            return None;
        };
        let state = self.ivars();
        // SAFETY: The description was validated and the error slot lives through this factory call.
        let unit = unsafe { unit::make(id, Session::new(desc), error) }?;
        if state.unit.set(unit.clone()).is_err() {
            // SAFETY: No second component can be published by this factory.
            unsafe { fail(error, au::kAudioUnitErr_Initialized) };
            return None;
        }
        if MainThreadMarker::new().is_some() {
            self.attach();
        } else {
            // SAFETY: The Objective-C runtime retains the receiver until
            // this no-argument selector runs on the main thread.
            unsafe {
                let () = msg_send![self, performSelectorOnMainThread: sel!(rsAttachProcessor),
                    withObject: std::ptr::null_mut::<objc2::runtime::AnyObject>(), waitUntilDone: false];
            }
        }
        Some(unit.into_super())
    }

    fn natural_size(&self) -> NSSize {
        let Some(unit) = self.ivars().unit.get() else {
            return NSSize::new(480., 320.);
        };
        let s = &unit.ivars().session;
        if let Some(editor) = s.editor {
            let size = (editor.size)(s.desc);
            return NSSize::new(f64::from(size.width), f64::from(size.height));
        }
        NSSize::new(
            480.,
            (100. + 48. * s.desc.params.len() as f64).clamp(180., 680.),
        )
    }

    fn attach(&self) {
        let state = self.ivars();
        let Some(unit) = state.unit.get() else {
            return;
        };
        if !state.visible.get() || state.editor.borrow().is_some() || state.attaching.replace(true)
        {
            return;
        }
        self.setPreferredContentSize(self.natural_size());
        let parent = self.view();
        let session = &unit.ivars().session;
        let editor = if let Some(factory) = session.editor {
            let raw = AppKitWindowHandle::new(NonNull::from(&*parent).cast());
            // SAFETY: The controller keeps the parent until viewWillDisappear.
            let handle = unsafe { WindowHandle::borrow_raw(raw.into()) };
            let read = Arc::clone(session);
            let panel = Panel {
                desc: &session.desc.metadata,
                value: Box::new(move |i| read.value(i)),
                reader: Feed::subscribe(session.feed.as_ref()),
            };
            let owner = Weak::new(&**unit);
            let notify = Rc::new(move |edit| {
                if let Some(unit) = owner.load() {
                    parameters::send(&unit, &unit.ivars().session, edit);
                }
            });
            (factory.open)(handle, native_size(parent.bounds().size), panel, notify)
                .filter(|child| child.visible(true))
                .map(Editor::Console)
        } else {
            None
        };
        // CoreAudioKit provides standard AU controls and also keeps the
        // parameters accessible if a GPU surface cannot be created.
        let child = editor.unwrap_or_else(|| {
            // A parameterless processor would otherwise open an empty panel.
            if session.desc.params.is_empty() {
                let info = NSView::initWithFrame(NSView::alloc(self.mtm()), parent.bounds());
                let message = format!("{} has no adjustable controls.", session.desc.plugin_name());
                let label = NSTextField::labelWithString(&NSString::from_str(&message), self.mtm());
                label.setTranslatesAutoresizingMaskIntoConstraints(false);
                info.addSubview(&label);
                label
                    .centerXAnchor()
                    .constraintEqualToAnchor(&info.centerXAnchor())
                    .setActive(true);
                label
                    .centerYAnchor()
                    .constraintEqualToAnchor(&info.centerYAnchor())
                    .setActive(true);
                parent.addSubview(&info);
                return Editor::Fixed(info);
            }
            // SAFETY: This controller and its child live on AppKit's thread.
            // CoreAudioKit retains the initialized unit and uses its parameter tree.
            let child = unsafe {
                let view = AUGenericViewController::initWithNibName_bundle(
                    AUGenericViewController::alloc(self.mtm()),
                    None,
                    None,
                );
                view.setAuAudioUnit(Some(unit));
                view
            };
            self.addChildViewController(&child);
            let view = child.view();
            view.setFrame(parent.bounds());
            parent.addSubview(&view);
            Editor::Standard(child)
        });
        state.editor.replace(Some(child));
        state.attaching.set(false);
    }
}
