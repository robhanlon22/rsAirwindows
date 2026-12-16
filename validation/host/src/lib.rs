//! Native verification for trusted local rsAirwindows builds.
//! The two hosts own the ABI calls. Processor tests supply one independent
//! Rust constructor at a time. The catalog supplies identity and controls.
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

mod au;
mod vst;

pub use au::{AuStream, AudioUnit, verify_bundle as check_au};

/// Largest block in the reference schedules.
pub const MAX_FRAMES: usize = 2048;
pub use vst::check_bundle as check_vst3;
pub use vst::{Format as Vst3Format, Vst3};

use airwindows_catalog::entries;
use airwindows_dsp::Metadata;
use std::{io, path::PathBuf};

/// Locate a locally built bundle, or a standalone test library built by xtask.
/// Each format has its own directory so a build cannot replace the other one.
fn binary(desc: &Metadata, format: &str, extension: &str) -> io::Result<PathBuf> {
    if let Some(root) = std::env::var_os("RSAIRWINDOWS_TEST_LIBS") {
        let entry = entries()
            .find(|entry| entry.metadata.id == desc.id)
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
    Ok(root
        .join(format)
        .join(format!("{name}.{extension}/Contents/MacOS/{name}")))
}
