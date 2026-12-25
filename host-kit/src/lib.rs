//! Validation tools for trusted local plug-ins. Each product supplies its
//! own host expectations, audio checks and editor dimensions.
//!
//! The optional native feature adds a parent window for GUI integration tests.
//! This crate is never linked into the audio plug-in.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

mod module;
pub use module::Module;

#[cfg(feature = "native")]
#[cfg_attr(target_os = "macos", path = "mac.rs")]
#[cfg_attr(windows, path = "win.rs")]
#[cfg_attr(target_os = "linux", path = "x11.rs")]
mod parent;

#[cfg(all(feature = "native", target_os = "macos"))]
pub use parent::CocoaUnit;
#[cfg(feature = "native")]
pub use parent::Window;

#[cfg(feature = "native")]
impl std::fmt::Debug for Window {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Window")
            .field("handle", &self.ptr())
            .finish_non_exhaustive()
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::Window;

    #[test]
    fn reject_empty_bounds_before_contacting_the_window_server() {
        assert!(Window::new(1, 0).is_err());
        assert!(Window::new(0, 1).is_err());
    }
}
