use clack_extensions::gui::{GuiApiType, GuiConfiguration, Window};
use clack_plugin::prelude::PluginError;
use raw_window_handle::{HasWindowHandle, WindowHandle};
use std::{cell::RefCell, rc::Rc};

const INVALID: PluginError = PluginError::Message("Invalid CLAP editor configuration or lifecycle");

/// Whether a configuration requests a native, parented view.
#[must_use]
pub fn supports(config: GuiConfiguration<'_>) -> bool {
    !config.is_floating && Some(config.api_type) == GuiApiType::default_for_current_platform()
}

/// The platform's native embedding API, if available.
#[must_use]
pub fn preferred_api() -> Option<GuiConfiguration<'static>> {
    Some(GuiConfiguration {
        api_type: GuiApiType::default_for_current_platform()?,
        is_floating: false,
    })
}

#[derive(Debug)]
enum State<S, V: ?Sized> {
    Empty,
    Creating,
    Opening(S),
    Ready(S, Option<Rc<V>>),
}

/// One host-owned child editor on the main thread. Use `()` for the size
/// when the editor already stores its size in the product session.
///
/// The host or editor may call back synchronously during creation, attachment
/// or destruction. We release the borrow first and never revive a closed view.
#[derive(Debug)]
pub struct Child<S, V: ?Sized> {
    state: RefCell<State<S, V>>,
    #[cfg(feature = "timer")]
    timer: std::cell::Cell<Option<clack_extensions::timer::TimerId>>,
}

impl<S, V: ?Sized> Default for Child<S, V> {
    fn default() -> Self {
        Self {
            state: RefCell::new(State::Empty),
            #[cfg(feature = "timer")]
            timer: std::cell::Cell::new(None),
        }
    }
}

impl<S: Copy, V: ?Sized> Child<S, V> {
    /// Run product setup once before accepting a parent.
    ///
    /// # Errors
    /// Rejects duplicate or cancelled creation and propagates setup failures.
    pub fn create(&self, init: impl FnOnce() -> Result<S, PluginError>) -> Result<(), PluginError> {
        if !matches!(*self.state.borrow(), State::Empty) {
            return Err(INVALID);
        }
        self.state.replace(State::Creating);
        let result = init();
        if !matches!(*self.state.borrow(), State::Creating) {
            return Err(INVALID);
        }
        match result {
            Ok(size) => {
                self.state.replace(State::Ready(size, None));
                Ok(())
            }
            Err(error) => {
                self.state.replace(State::Empty);
                Err(error)
            }
        }
    }

    /// Forget the accepted size and relinquish the child, if attached.
    /// Timed editors must instead use `destroy_with_timer` to also unregister.
    pub fn destroy(&self) {
        drop(self.state.replace(State::Empty));
    }

    /// Return the last accepted size for this instance.
    #[must_use]
    pub fn size(&self) -> Option<S> {
        match *self.state.borrow() {
            State::Ready(size, _) | State::Opening(size) => Some(size),
            State::Empty | State::Creating => None,
        }
    }

    /// Record a size accepted by the product and any attached editor.
    ///
    /// # Errors
    /// Rejects changes outside a created editor or mid-attachment.
    pub fn set_size(&self, size: S) -> Result<(), PluginError> {
        let State::Ready(current, _) = &mut *self.state.borrow_mut() else {
            return Err(INVALID);
        };
        *current = size;
        Ok(())
    }

    /// Whether creation succeeded and the editor has yet to be destroyed.
    #[must_use]
    pub fn is_created(&self) -> bool {
        self.size().is_some()
    }

    /// Whether a native child was opened successfully.
    #[must_use]
    pub fn is_attached(&self) -> bool {
        matches!(*self.state.borrow(), State::Ready(_, Some(_)))
    }

    /// Obtain the child for a synchronous editor call.
    ///
    /// # Errors
    /// Returns an error if there is no attached view.
    pub fn view(&self) -> Result<Rc<V>, PluginError> {
        match &*self.state.borrow() {
            State::Ready(_, Some(view)) => Ok(Rc::clone(view)),
            _ => Err(INVALID),
        }
    }

    /// Open a view in the supplied native parent. Failed opens can be retried.
    ///
    /// # Errors
    /// Rejects duplicate or cancelled opens, invalid or foreign window handles
    /// and attempts before creation. Propagates product-specific errors.
    pub fn attach(
        &self,
        window: Window<'_, '_>,
        open: impl FnOnce(WindowHandle<'_>, S) -> Result<Rc<V>, PluginError>,
    ) -> Result<(), PluginError> {
        if Some(window.api_type()) != GuiApiType::default_for_current_platform()
            || window.as_generic_ptr().is_null()
        {
            return Err(INVALID);
        }
        let size = match *self.state.borrow() {
            State::Ready(size, None) => size,
            _ => return Err(INVALID),
        };
        let parent = window.window_handle().map_err(|_| INVALID)?;
        self.state.replace(State::Opening(size));
        let result = open(parent, size);
        if !matches!(*self.state.borrow(), State::Opening(_)) {
            return Err(INVALID);
        }
        match result {
            Ok(view) => {
                self.state.replace(State::Ready(size, Some(view)));
                Ok(())
            }
            Err(error) => {
                self.state.replace(State::Ready(size, None));
                Err(error)
            }
        }
    }
}

#[cfg(feature = "timer")]
mod timer {
    use super::{Child, INVALID};
    use clack_extensions::timer::{HostTimer, TimerId};
    use clack_plugin::prelude::{HostMainThreadHandle, PluginError};

    impl<S: Copy, V: ?Sized> Child<S, V> {
        /// Create a child and request a 25 ms UI-thread poll for X11 gestures.
        /// Pair this with [Self::destroy_with_timer].
        ///
        /// # Errors
        /// Propagates creation and timer registration failures. If the host
        /// closes this child during registration, release the cancelled ID.
        pub fn create_with_timer(
            &self,
            host: &HostMainThreadHandle<'_>,
            init: impl FnOnce() -> Result<S, PluginError>,
        ) -> Result<(), PluginError> {
            let timer = host.get_extension::<HostTimer>().ok_or(INVALID)?;
            self.register(
                init,
                || timer.register_timer(host, 25).map_err(|_| INVALID),
                |id| {
                    let _ = timer.unregister_timer(host, id);
                },
            )
        }

        /// Close a timed editor without affecting a child created by a callback.
        pub fn destroy_with_timer(&self, host: &HostMainThreadHandle<'_>) {
            self.unregister(|id| {
                if let Some(timer) = host.get_extension::<HostTimer>() {
                    let _ = timer.unregister_timer(host, id);
                }
            });
        }

        /// The current registration. Ignore callbacks with other IDs.
        #[must_use]
        pub fn timer_id(&self) -> Option<TimerId> {
            self.timer.get()
        }

        fn register(
            &self,
            init: impl FnOnce() -> Result<S, PluginError>,
            request: impl FnOnce() -> Result<TimerId, PluginError>,
            cancel: impl FnOnce(TimerId),
        ) -> Result<(), PluginError> {
            let mut pending = None;
            let result = self.create(|| {
                let size = init()?;
                pending = Some(request()?);
                Ok(size)
            });
            if let Some(id) = pending {
                if result.is_ok() {
                    self.timer.set(Some(id));
                } else {
                    cancel(id);
                }
            }
            result
        }

        fn unregister(&self, release: impl FnOnce(TimerId)) {
            let previous = self.timer.take();
            self.destroy();
            if let Some(id) = previous {
                release(id);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::preferred_api;
        use clack_extensions::gui::Window;
        use std::{cell::Cell, ptr, rc::Rc};

        #[test]
        fn cancelled_registration_releases_only_the_pending_timer() {
            let child = Child::<(), ()>::default();
            let cancelled = Cell::new(None);
            let result = child.register(
                || Ok(()),
                || {
                    child.unregister(|_| panic!("pending timer is still local"));
                    child.register(|| Ok(()), || Ok(TimerId(2)), |_| panic!("replacement"))?;
                    Ok(TimerId(1))
                },
                |id| cancelled.set(Some(id)),
            );
            assert!(result.is_err());
            assert_eq!(cancelled.get(), Some(TimerId(1)));
            assert_eq!(child.timer_id(), Some(TimerId(2)));
            assert!(
                child
                    .register(|| Ok(()), || panic!("duplicate timer"), |_| panic!())
                    .is_err()
            );
        }

        struct Reopen(Box<dyn Fn()>);
        impl Drop for Reopen {
            fn drop(&mut self) {
                (self.0)();
            }
        }

        #[test]
        fn an_editor_recreated_during_close_keeps_its_own_timer() {
            let child = Rc::new(Child::<(), Reopen>::default());
            child
                .register(|| Ok(()), || Ok(TimerId(5)), |_| panic!())
                .expect("create");
            let window = Window::from_generic_ptr(
                preferred_api().expect("native API").api_type,
                ptr::dangling_mut(),
            );
            let weak = Rc::downgrade(&child);
            child
                .attach(window, |_, ()| {
                    Ok(Rc::new(Reopen(Box::new(move || {
                        let child = weak.upgrade().expect("owner alive");
                        assert_eq!(child.timer_id(), None);
                        child
                            .register(|| Ok(()), || Ok(TimerId(6)), |_| panic!())
                            .expect("reopen");
                    }))))
                })
                .expect("attach");
            let released = Cell::new(None);
            child.unregister(|id| released.set(Some(id)));
            assert_eq!(released.get(), Some(TimerId(5)));
            assert_eq!(child.timer_id(), Some(TimerId(6)));
        }
    }
}
