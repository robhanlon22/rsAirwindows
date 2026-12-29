//! The LV2 control-port convention shared by discovery and the Linux adapter.
//! Signal ports 0–3 are stereo input, then stereo output. The processor's
//! controls are followed by the standard enabled and latency ports.

use airwindows_dsp::Metadata;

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
///
/// # Panics
/// Panics if `i` is outside this processor's parameter list.
#[must_use]
pub fn plain(desc: &Metadata, i: usize, value: f32) -> f32 {
    let p = &desc.params[i];
    let x = value.clamp(0., 1.);
    if let Some((lo, hi, _)) = p.lv2_range() {
        (f64::from(x) * (hi - lo) + lo) as f32
    } else if desc.menu(i).is_some() {
        p.plain(f64::from(x)) as f32
    } else {
        x
    }
}

/// Interpret a host float. Preserve exact factory defaults after a round trip
/// through a single-precision plain range or a discrete selector.
#[must_use]
pub fn normalized(desc: &Metadata, i: usize, value: f32) -> Option<f32> {
    let p = desc.params.get(i)?;
    if !value.is_finite() {
        return None;
    }
    if let Some(menu) = desc.menu(i) {
        let choice = (value.round() as usize).min(menu.labels.len() - 1);
        if choice == menu.index(p.default) {
            return Some(p.default);
        }
        return desc.menu_value(i, choice).map(|v| v as f32);
    }
    if let Some((lo, hi, _)) = p.lv2_range() {
        return Some(if value == plain(desc, i, p.default) {
            p.default
        } else if value <= lo as f32 {
            0.
        } else if value >= hi as f32 {
            1.
        } else {
            ((f64::from(value) - lo) / (hi - lo)) as f32
        });
    }
    Some(value.clamp(0., 1.))
}
