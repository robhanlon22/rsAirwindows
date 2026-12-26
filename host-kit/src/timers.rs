//! Host-side checks for the CLAP and VST3 editor poll timers. The product's
//! validation code drives the callbacks on the same thread that created the UI.
use anyhow::{Context, Result, ensure};
use clack_extensions::timer::{HostTimerImpl, TimerId};
use clack_host::{host::MainThreadHandler, prelude::HostError};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use vst3::{
    Class, ComPtr, ComRef, ComWrapper,
    Steinberg::{
        IPlugFrame, IPlugFrameTrait, IPlugView,
        Linux::{
            FileDescriptor, IEventHandler, IRunLoop, IRunLoopTrait, ITimerHandler,
            ITimerHandlerTrait, TimerInterval,
        },
        ViewRect, kNotImplemented, kResultFalse, kResultOk, tresult,
    },
};

#[derive(Debug, Default)]
struct State {
    active: Cell<Option<TimerId>>,
    next: Cell<u32>,
    invalid: Cell<bool>,
}

/// A CLAP main-thread timer handler. Each clone observes the same registrations.
#[derive(Clone, Debug, Default)]
pub struct ClapTimers(Rc<State>);

impl ClapTimers {
    /// The current timer ID. Reopening an editor must request a new ID.
    #[must_use]
    pub fn active(&self) -> Option<TimerId> {
        self.0.active.get()
    }

    /// Confirm the X11 timer's lifetime and absence on other platforms.
    ///
    /// # Errors
    /// Returns an error for duplicate timers, stale IDs, the wrong interval or
    /// a missing or leaked registration.
    pub fn verify(&self, created: bool) -> Result<()> {
        ensure!(!self.0.invalid.get(), "invalid CLAP timer request");
        ensure!(
            self.active().is_some() == (created && cfg!(target_os = "linux")),
            "unexpected CLAP timer lifetime"
        );
        Ok(())
    }
}

impl MainThreadHandler<'_> for ClapTimers {}

impl HostTimerImpl for ClapTimers {
    fn register_timer(&self, period: u32) -> Result<TimerId, HostError> {
        if period != 25 || self.active().is_some() {
            self.0.invalid.set(true);
            return Err(HostError::Message(
                "unexpected poll interval or duplicate timer",
            ));
        }
        let next = self.0.next.get() + 1;
        self.0.next.set(next);
        let id = TimerId(next);
        self.0.active.set(Some(id));
        Ok(id)
    }

    fn unregister_timer(&self, id: TimerId) -> Result<(), HostError> {
        if self.active() != Some(id) {
            self.0.invalid.set(true);
            return Err(HostError::Message("unknown timer"));
        }
        self.0.active.set(None);
        Ok(())
    }
}

/// VST3 frame and run loop for one editor under test.
pub struct Vst3Frame(RefCell<Option<ComPtr<ITimerHandler>>>);

impl std::fmt::Debug for Vst3Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Vst3Frame")
            .field("registered", &self.0.borrow().is_some())
            .finish()
    }
}

impl Class for Vst3Frame {
    type Interfaces = (IPlugFrame, IRunLoop);
}

impl IPlugFrameTrait for Vst3Frame {
    unsafe fn resizeView(&self, _: *mut IPlugView, _: *mut ViewRect) -> tresult {
        kNotImplemented
    }
}

impl IRunLoopTrait for Vst3Frame {
    unsafe fn registerEventHandler(&self, _: *mut IEventHandler, _: FileDescriptor) -> tresult {
        kNotImplemented
    }
    unsafe fn unregisterEventHandler(&self, _: *mut IEventHandler) -> tresult {
        kNotImplemented
    }
    unsafe fn registerTimer(&self, handler: *mut ITimerHandler, ms: TimerInterval) -> tresult {
        // SAFETY: The plug-in lends a live timer for registration.
        let Some(handler) = (unsafe { ComRef::from_raw(handler) }) else {
            return kResultFalse;
        };
        if self.0.borrow().is_some() || ms != 25 {
            return kResultFalse;
        }
        self.0.replace(Some(handler.to_com_ptr()));
        kResultOk
    }
    unsafe fn unregisterTimer(&self, handler: *mut ITimerHandler) -> tresult {
        if self
            .0
            .borrow()
            .as_ref()
            .is_none_or(|h| h.as_ptr() != handler)
        {
            return kResultFalse;
        }
        drop(self.0.take());
        kResultOk
    }
}

impl Vst3Frame {
    /// Create the host-side test handle and the interface passed to setFrame.
    ///
    /// # Errors
    /// Fails if the wrapper cannot expose an IPlugFrame.
    pub fn create() -> Result<(ComWrapper<Self>, ComPtr<IPlugFrame>)> {
        let frame = ComWrapper::new(Self(RefCell::default()));
        let ptr = frame.to_com_ptr().context("missing IPlugFrame")?;
        Ok((frame, ptr))
    }

    /// Verify the timer lifetime and poll one attached X11 editor, if present.
    ///
    /// # Errors
    /// Fails if a view missed registration or left a timer after removal.
    pub fn check(&self, attached: bool) -> Result<()> {
        let timer = self.0.borrow().clone();
        ensure!(
            timer.is_some() == (cfg!(target_os = "linux") && attached),
            "VST3 timer registration"
        );
        if let Some(timer) = timer {
            // SAFETY: Poll only a retained timer on the UI thread, with no
            // outstanding borrow should the callback remove itself.
            unsafe { timer.onTimer() };
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clap_reopen_detects_stale_unregisters() {
        let timers = ClapTimers::default();
        let handler = timers.clone();
        let first = handler.register_timer(25).expect("first timer");
        assert_eq!(timers.active(), Some(first));
        handler.unregister_timer(first).expect("cleanup");
        timers.verify(false).expect("detached");
        let second = handler.register_timer(25).expect("second timer");
        assert_ne!(first, second);
        assert!(handler.unregister_timer(first).is_err());
        assert_eq!(timers.active(), Some(second));
        handler.unregister_timer(second).expect("cleanup");
        assert!(timers.verify(false).is_err());
    }

    #[test]
    fn frame_without_view_has_no_timer() -> Result<()> {
        let (frame, ptr) = Vst3Frame::create()?;
        assert!(ptr.cast::<IRunLoop>().is_some());
        frame.check(false)
    }
}
