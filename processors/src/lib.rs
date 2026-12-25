//! Link Airwindows processors directly into a Rust program.
//!
//! By default this crate includes the entire catalog. Disable default features
//! and select individual module names to compile only the processors you need.
//!
//! ```
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airwindows_processors::{Controls, Mode, find};
//!
//! # if cfg!(any(feature = "all", all(feature = "purest_drive", feature = "to_tape6"))) {
//! let mut drive = find("PurestDrive").ok_or("missing drive")?.prepare(48_000., Mode::Clean)?;
//! let mut tape = find("ToTape6").ok_or("missing tape")?.prepare(48_000., Mode::Seeded(42))?;
//! let x = drive.process_frame([0.2, -0.1], Controls::Independent(&[[0.3, 0.8]]))?;
//! let _output = tape.process_frame(x, Controls::Shared(&[0.5, 0.5, 0.5, 0.4, 0.5, 1.]))?;
//! assert_eq!(tape.latency_frames(), 53);
//! # }
//! # Ok(())
//! # }
//! ```
//!
//! [Mode::Plugin] follows the native double path at 44.1–192 kHz.
//! [Mode::Clean] keeps intentional sound and removes incidental noise.
//! Check [Entry::rates], [Entry::activation_rate], [Entry::may_generate],
//! [Entry::dry_setting] and [Entry::supports_independent] at setup.
//! Prepare and drop outside the render loop. Call [Processor::reset] to replay.
#![forbid(unsafe_code)]
// --all-targets requests a unit-test build even with lib.test = false.
// Only native crates run plugin!'s host tests. The public API has integration tests.
#![cfg(not(test))]

pub use airwindows_dsp::{
    Descriptor,
    direct::{Controls, Entry, Error, Mode, Processor},
};

include!(concat!(env!("OUT_DIR"), "/processors.rs"));

/// Linked processors in stable catalog order.
pub fn entries() -> impl ExactSizeIterator<Item = &'static Entry> {
    ENTRIES.iter()
}

/// Look up a linked processor by exact catalog name, with an optional `rs` prefix.
#[must_use]
pub fn find(name: &str) -> Option<&'static Entry> {
    entries().find(|entry| entry.descriptor().matches_name(name))
}
