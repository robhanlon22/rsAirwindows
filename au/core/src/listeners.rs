//! AUv2 property notifications. Registration runs outside audio processing.
use atomic_refcell::AtomicRefCell;
use objc2_audio_toolbox::{self as au, AudioUnit};
use std::ffi::c_void;

const BUSY: i32 = au::kAudioUnitErr_CannotDoInCurrentContext;
const INVALID: i32 = au::kAudioUnitErr_InvalidPropertyValue;

/// A property listener may use a null context.
pub type ListenerProc = unsafe extern "C" fn(*mut c_void, AudioUnit, u32, u32, u32);

#[derive(Debug)]
struct Listener {
    id: u32,
    function: ListenerProc,
    context: *mut c_void,
}

/// Per-instance property observers. Notification never waits for a writer.
#[derive(Default, Debug)]
pub struct Listeners(AtomicRefCell<Vec<Listener>>);

impl Listeners {
    /// Register an observer on the control thread.
    ///
    /// # Safety
    /// The host keeps the callback and its context valid until successful
    /// removal or the unit closes, including any concurrent notifications.
    ///
    /// # Errors
    /// Rejects missing callbacks and concurrent changes or notification.
    pub unsafe fn add(
        &self,
        id: u32,
        function: Option<ListenerProc>,
        context: *mut c_void,
    ) -> Result<(), i32> {
        let function = function.ok_or(INVALID)?;
        self.0.try_borrow_mut().map_err(|_| BUSY)?.push(Listener {
            id,
            function,
            context,
        });
        Ok(())
    }

    /// Remove the given observer for one context (including null), or all
    /// matching registrations when `context` is `None`.
    ///
    /// # Errors
    /// Rejects missing callbacks and concurrent changes or notification.
    pub fn remove(
        &self,
        id: u32,
        function: Option<ListenerProc>,
        context: Option<*mut c_void>,
    ) -> Result<(), i32> {
        let function = function.ok_or(INVALID)?;
        self.0
            .try_borrow_mut()
            .map_err(|_| BUSY)?
            .retain(|listener| {
                listener.id != id
                    || !std::ptr::fn_addr_eq(listener.function, function)
                    || context.is_some_and(|ctx| ctx != listener.context)
            });
        Ok(())
    }

    /// Notify listeners for a changed property without borrowing processing state.
    ///
    /// # Safety
    /// `instance` must be the live unit associated with these registrations.
    /// Release any state that an observer can access before calling this method.
    pub unsafe fn notify(&self, instance: AudioUnit, id: u32, scope: u32, elem: u32) {
        if let Ok(listeners) = self.0.try_borrow() {
            for listener in listeners.iter().filter(|listener| listener.id == id) {
                // SAFETY: Successful registration guarantees a live callback
                // and context. The shared borrow prevents concurrent removal.
                unsafe { (listener.function)(listener.context, instance, id, scope, elem) };
            }
        }
    }
}
