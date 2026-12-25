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
pub struct Child<S, V: ?Sized>(RefCell<State<S, V>>);

impl<S, V: ?Sized> Default for Child<S, V> {
    fn default() -> Self {
        Self(RefCell::new(State::Empty))
    }
}

impl<S: Copy, V: ?Sized> Child<S, V> {
    /// Run product setup once before accepting a parent.
    ///
    /// # Errors
    /// Rejects duplicate or cancelled creation and propagates setup failures.
    pub fn create(&self, init: impl FnOnce() -> Result<S, PluginError>) -> Result<(), PluginError> {
        if !matches!(*self.0.borrow(), State::Empty) {
            return Err(INVALID);
        }
        self.0.replace(State::Creating);
        let result = init();
        if !matches!(*self.0.borrow(), State::Creating) {
            return Err(INVALID);
        }
        match result {
            Ok(size) => {
                self.0.replace(State::Ready(size, None));
                Ok(())
            }
            Err(error) => {
                self.0.replace(State::Empty);
                Err(error)
            }
        }
    }

    /// Forget the accepted size and relinquish the child, if attached.
    pub fn destroy(&self) {
        drop(self.0.replace(State::Empty));
    }

    /// Return the last accepted size for this instance.
    #[must_use]
    pub fn size(&self) -> Option<S> {
        match *self.0.borrow() {
            State::Ready(size, _) | State::Opening(size) => Some(size),
            State::Empty | State::Creating => None,
        }
    }

    /// Record a size accepted by the product and any attached editor.
    ///
    /// # Errors
    /// Rejects changes outside a created editor or mid-attachment.
    pub fn set_size(&self, size: S) -> Result<(), PluginError> {
        let State::Ready(current, _) = &mut *self.0.borrow_mut() else {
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
        matches!(*self.0.borrow(), State::Ready(_, Some(_)))
    }

    /// Obtain the child for a synchronous editor call.
    ///
    /// # Errors
    /// Returns an error if there is no attached view.
    pub fn view(&self) -> Result<Rc<V>, PluginError> {
        match &*self.0.borrow() {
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
        let size = match *self.0.borrow() {
            State::Ready(size, None) => size,
            _ => return Err(INVALID),
        };
        let parent = window.window_handle().map_err(|_| INVALID)?;
        self.0.replace(State::Opening(size));
        let result = open(parent, size);
        if !matches!(*self.0.borrow(), State::Opening(_)) {
            return Err(INVALID);
        }
        match result {
            Ok(view) => {
                self.0.replace(State::Ready(size, Some(view)));
                Ok(())
            }
            Err(error) => {
                self.0.replace(State::Ready(size, None));
                Err(error)
            }
        }
    }
}
