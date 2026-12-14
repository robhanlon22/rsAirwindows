//! Airwindows processing without a host SDK. Select a descriptor from [CATALOG],
//! create one [Effect] per plug-in instance and retain it across buffers.
#![forbid(unsafe_code)]

include!("shared.rs");

#[expect(
    clippy::approx_constant,
    reason = "Airwindows' rounded DSP coefficients are part of the reference sound"
)]
mod effects;
pub use effects::{CATALOG, MODULES};
