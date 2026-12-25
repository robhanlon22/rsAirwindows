//! Deliver X11 child events on VST3's UI thread.
use airwindows_panel::View;
use std::rc::{Rc, Weak};
use vst3::{
    Class, ComPtr, ComWrapper,
    Steinberg::{
        IPlugFrame,
        Linux::{IRunLoop, IRunLoopTrait, ITimerHandler, ITimerHandlerTrait},
        kResultOk,
    },
};

struct Callback(Weak<dyn View>);

impl Class for Callback {
    type Interfaces = (ITimerHandler,);
}

impl ITimerHandlerTrait for Callback {
    unsafe fn onTimer(&self) {
        if let Some(child) = self.0.upgrade() {
            child.poll();
        }
    }
}

pub(super) struct Timer {
    run_loop: ComPtr<IRunLoop>,
    handler: ComPtr<ITimerHandler>,
}

impl Timer {
    pub(super) fn start(frame: &ComPtr<IPlugFrame>, child: &Rc<dyn View>) -> Option<Self> {
        let run_loop = frame.cast::<IRunLoop>()?;
        let handler =
            ComWrapper::new(Callback(Rc::downgrade(child))).to_com_ptr::<ITimerHandler>()?;
        // SAFETY: Timer holds both references until unregistration in Drop.
        if unsafe { run_loop.registerTimer(handler.as_ptr(), 25) } != kResultOk {
            return None;
        }
        Some(Self { run_loop, handler })
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        // SAFETY: This exact handler is registered on the retained loop.
        unsafe {
            self.run_loop.unregisterTimer(self.handler.as_ptr());
        }
    }
}
