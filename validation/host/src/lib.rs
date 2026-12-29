//! Native verification for trusted local rsAirwindows builds.
//! The test hosts own the ABI calls. Processor tests supply one independent
//! Rust constructor at a time. The catalog supplies identity and controls.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

#[cfg(target_os = "macos")]
mod au;
mod clap;
#[cfg(all(target_os = "macos", feature = "editor-checks"))]
mod editor;
#[cfg(all(target_os = "macos", feature = "editor-checks"))]
pub use editor::check_console_views;
mod vst;

// Finish in portrait so the edit probes address actual reflowed controls.
// X3 must also survive the transition to a meter and back.
#[cfg(feature = "editor-checks")]
fn editor_sizes(desc: &Metadata) -> impl Iterator<Item = (u16, u16)> {
    [(1120, 245)]
        .into_iter()
        .chain(matches!(desc.name, "ConsoleX3" | "ConsoleX3Mono").then_some((640, 148)))
        .chain([(320, 720)])
}

#[cfg(all(feature = "editor-checks", target_os = "macos"))]
fn gesture_id(desc: &Metadata, pass: usize) -> Option<u32> {
    (pass == 0).then(|| desc.params.len() as u32 - 1)
}

#[cfg(all(feature = "editor-checks", target_os = "linux"))]
fn gesture_id(desc: &Metadata, _: usize) -> Option<u32> {
    // Never synthesize input on a regular desktop. The dedicated Xvfb test
    // opts in explicitly and targets High in the first cell of the 320 × 720 desk.
    (desc.name == "ConsoleX2Pre" && std::env::var("RSAIRWINDOWS_XVFB_DRAG").as_deref() == Ok("1"))
        .then_some(2)
}

/// Exercise a packaged console in a real X11 or Win32 host.
///
/// # Errors
/// Returns an error on a missing GUI, an unsupported format or a native fault.
///
/// # Panics
/// Panics on an unexpected host interface, meter reading or child lifetime.
#[cfg(all(feature = "editor-checks", not(target_os = "macos")))]
pub fn check_console_view(desc: &Metadata, format: &str) -> Result<(), Box<dyn std::error::Error>> {
    match format {
        "clap" => clap::check_view(desc),
        "vst3" => vst::check_view(desc),
        _ => Err("expected clap or vst3".into()),
    }
}

pub use clap::{ClapStream, check_bundle as check_clap, check_controls as check_clap_controls};

#[cfg(target_os = "macos")]
pub use au::{AuStream, AudioUnit, verify_bundle as check_au};

/// Largest block in the reference schedules.
pub const MAX_FRAMES: usize = 2048;
pub use vst::Vst3;
pub use vst::check_bundle as check_vst3;

/// Sample format of the native CLAP and VST3 buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SampleFormat {
    /// 32-bit host buffers, including single-precision dither.
    Single,
    /// 64-bit host buffers.
    Double,
}

impl SampleFormat {
    fn is_single(self) -> bool {
        self == Self::Single
    }

    fn host_sample(self, sample: f64) -> f64 {
        match self {
            Self::Double if sample.is_subnormal() => 0.0,
            Self::Double => sample,
            Self::Single if (sample as f32).is_subnormal() => 0.0,
            Self::Single => f64::from(sample as f32),
        }
    }
}

// A Dry/Wet edit must not turn one host callback into several peak scans.
// The tiny edits at frames 2 and 3 split the audio before either peak,
// while changing the cubic wet mix by at most 1e-9.
fn check_meltdown<const N: usize>(
    render: impl FnOnce([[f64; N]; 2], [(usize, f64); 4]) -> [[f64; N]; 2],
) {
    let mut input = [[0.25; N], [-0.25; N]];
    input[0][3] = 2.;
    input[1][7] = -2.;
    // The scan must use the same sanitized samples as the audio pass.
    input[0][N - 1] = f64::INFINITY;
    let [left, right] = render(input, [(0, 1.), (2, 0.999), (3, 1.), (8, 0.)]);
    for (i, expected) in [0.21875, 0.1875, 0.15625, 1.].into_iter().enumerate() {
        assert!(
            (left[i] - expected).abs() < 2e-7,
            "Meltdown L[{i}] = {}",
            left[i]
        );
    }
    for (i, &sample) in right[..8].iter().enumerate() {
        let expected = if i == 7 {
            -1.
        } else {
            -0.25 + (i + 1) as f64 / 64.
        };
        assert!(
            (sample - expected).abs() < 2e-7,
            "Meltdown R[{i}] = {sample}"
        );
    }
}

use airwindows_catalog::entries;
use airwindows_dsp::Metadata;
use std::{io, path::PathBuf};

/// Locate a locally built bundle, or a standalone test library built by xtask.
/// Each format has its own directory so a build cannot replace the other one.
fn binary(desc: &Metadata, format: &str, extension: &str) -> io::Result<PathBuf> {
    if let Some(root) = std::env::var_os("RSAIRWINDOWS_TEST_LIBS") {
        let entry = entries()
            .find(|entry| entry.metadata.name == desc.name)
            .ok_or_else(|| io::Error::other(format!("unknown effect {}", desc.name)))?;
        return Ok(PathBuf::from(root)
            .join(format)
            .join("debug")
            .join(entry.library_name()));
    }
    let name = desc.plugin_name();
    let root = std::env::var_os("RSAIRWINDOWS_BUNDLES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dist"),
        PathBuf::from,
    );
    let relative = if format == "clap" {
        format!("{name}.clap").into()
    } else if format == "vst3" {
        airwindows_packaging::Target::Native.vst3_path(&name)?
    } else {
        format!("{name}.{extension}/Contents/MacOS/{name}").into()
    };
    Ok(root.join(format).join(relative))
}

#[cfg(test)]
mod tests {
    use super::SampleFormat::{Double, Single};

    #[test]
    fn classify_subnormal_output_at_the_buffer_precision() {
        let widened = f64::from(f32::from_bits(1));
        assert_eq!(Single.host_sample(widened), 0.);
        assert_eq!(Double.host_sample(widened), widened);
        assert_eq!(Double.host_sample(f64::from_bits(1)), 0.);
        assert_eq!(
            Single.host_sample(f64::from(f32::MIN_POSITIVE)),
            f64::from(f32::MIN_POSITIVE)
        );
    }
}
