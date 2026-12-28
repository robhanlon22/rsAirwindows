//! Native GPUI console editors. No global application or host event loop.
pub(crate) use airwindows_gpui::{baseview, gpui};
mod canvas;
mod desk;
mod layout;
mod meter;
mod paint;
#[cfg(test)]
mod tests;
mod units;
mod window;

/// Embedded GPUI editor for ConsoleX, H, X2, X3 and R.
pub const EDITOR: airwindows_panel::Factory = airwindows_panel::Factory {
    size: layout::size,
    open: window::open,
};

pub use airwindows_gpui::Palette;
pub use canvas::{Canvas, Rect, Type};
pub use desk::{Console, PointerState};
