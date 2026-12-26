//! The LV2 control-port convention shared by discovery and the Linux adapter.
//! Signal ports 0–3 are stereo input, then stereo output. The processor's
//! controls are followed by the standard enabled and latency ports.

use airwindows_dsp::{Metadata, Parameter};

#[cfg(target_os = "linux")]
mod plugin;
#[cfg(target_os = "linux")]
mod ui;
#[cfg(target_os = "linux")]
include!(concat!(env!("OUT_DIR"), "/descriptors.rs"));

/// First processor control, after two inputs and two outputs.
pub const FIRST: usize = 4;

/// Stable URI prefix shared by the plug-in and its optional X11 UI.
pub const PREFIX: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "#");

/// Plain values for linear controls and menus. Nonlinear controls retain
/// their full normalized range, including endpoints with infinite readouts.
#[must_use]
pub fn plain(parameter: &Parameter, value: f32) -> f32 {
    parameter.host_value(f64::from(value)) as f32
}

/// Interpret a host float. Preserve exact factory defaults after a round trip
/// through a single-precision plain range or a discrete selector.
#[must_use]
pub fn normalized(desc: &Metadata, i: usize, value: f32) -> Option<f32> {
    let parameter = desc.params.get(i)?;
    let value = if desc.menu(i).is_some() {
        value.round()
    } else {
        value
    };
    if value == plain(parameter, parameter.default) {
        Some(parameter.default)
    } else {
        parameter
            .normalize_host_value(f64::from(value))
            .map(|v| v as f32)
    }
}
