//! The inert interface between native plug-in adapters and the console editor.
//! Only the selected console binaries link the window system and GPU backend.
#![forbid(unsafe_code)]

mod feed;

use airwindows_dsp::Metadata;
pub use airwindows_dsp::console::meter::Reading;
pub use feed::{Feed, Reader};
use raw_window_handle::WindowHandle;
use std::{rc::Rc, sync::Arc};

/// Host units. AppKit uses points, Windows and X11 use physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub struct Size {
    /// Horizontal extent.
    pub width: u32,
    /// Vertical extent.
    pub height: u32,
}

impl Size {
    /// Scale both axes together, rounding just once.
    pub fn scaled(self, factor: f64) -> Self {
        let scale = |n| (f64::from(n) * factor).round() as u32;
        Self {
            width: scale(self.width),
            height: scale(self.height),
        }
    }

    /// Bound each axis independently. A narrow strip, a full-width console
    /// and (on X3) a compact meter are all valid host requests.
    pub fn fit(self, requested: Self) -> Self {
        let axis = |value: u32, natural: u32, minimum| {
            value.clamp(minimum, natural.saturating_mul(4).max(minimum))
        };
        Self {
            width: axis(requested.width, self.width, 128),
            height: axis(requested.height, self.height, 96),
        }
    }
}

/// All edits use the kernel's normalized domain, including discrete menus.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Edit {
    /// Open a host automation gesture for this parameter.
    Begin(usize),
    /// Change the parameter, preserving its descriptor index.
    Set(usize, f32),
    /// Close a host automation gesture.
    End(usize),
    /// Service any main-thread-only transport, such as VST3 meter messages.
    Poll,
}

/// Host callbacks execute only on the host UI thread, including on X11.
pub type Notify = Rc<dyn Fn(Edit)>;

/// Everything the window may read, even when the host and renderer have
/// distinct event loops. No raw plug-in or host object crosses that boundary.
pub struct Panel {
    /// Static metadata, also used for automation and preset readouts.
    pub desc: &'static Metadata,
    /// Read a parameter from the adapter's atomically published value bank.
    pub value: Box<dyn Fn(usize) -> f32 + Send + Sync>,
    /// Nonblocking audio observations for this instance.
    pub reader: Reader,
}

impl std::fmt::Debug for Panel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Panel")
            .field("name", &self.desc.name)
            .finish_non_exhaustive()
    }
}

/// A host-owned child. Dropping the view destroys its window and timers.
pub trait View {
    /// Resize in native host units.
    fn resize(&self, size: Size) -> bool;
    /// Make the child visible or temporarily hide it.
    fn visible(&self, show: bool) -> bool;
    /// Drain events from a separate window loop on the host thread.
    fn poll(&self);
}

/// Create a native child window on the host's UI thread.
pub type Open = fn(WindowHandle<'_>, Size, Panel, Notify) -> Option<Box<dyn View>>;

/// The editor entry points compiled into one console binary.
#[derive(Debug, Clone, Copy)]
pub struct Factory {
    /// Natural size at 100 percent.
    pub size: fn(&Metadata) -> Size,
    /// Attach to a live native parent, initially hidden.
    pub open: Open,
}

impl Factory {
    /// Create a per-instance stream, leaving the unmetered ConsoleR idle.
    pub fn stream(editor: Option<Self>, desc: &Metadata) -> Option<Arc<Feed>> {
        (editor.is_some() && !matches!(desc.name, "ConsoleR" | "ConsoleRMono"))
            .then(|| Arc::new(Feed::default()))
    }
}

#[cfg(test)]
mod tests {
    use super::Size;

    #[test]
    fn fit_limits_each_axis_independently() {
        let natural = Size {
            width: 982,
            height: 736,
        };
        for (width, height) in [(128, 2100), (1200, 96), (170, 170), (720, 360)] {
            let size = Size { width, height };
            assert_eq!(natural.fit(size), size);
        }
        assert_eq!(
            natural.fit(Size {
                width: 0,
                height: u32::MAX
            }),
            Size {
                width: 128,
                height: 2944
            }
        );
        assert_eq!(
            natural.fit(Size {
                width: u32::MAX,
                height: 0
            }),
            Size {
                width: 3928,
                height: 96
            }
        );
    }
}
