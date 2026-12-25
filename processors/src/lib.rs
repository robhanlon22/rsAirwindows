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
//!
//! # Planning compensation and automation
//!
//! Use [Entry::latency_frames] for defaults or [Entry::configured_latency_frames]
//! for the settings you will render. Both include graph conversion without
//! constructing a processor. The descriptor alone describes the plug-in clock.
//!
//! ```
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airwindows_processors::{Controls, Mode, find};
//! # if cfg!(any(feature = "all", feature = "ad_clip7")) {
//! let clip = find("ADClip7").ok_or("missing ADClip7")?;
//! assert_eq!(clip.latency_frames(8000., Mode::Clean)?, 47);
//! # }
//! # if cfg!(any(feature = "all", feature = "madoggy")) {
//! let entry = find("Madoggy").ok_or("missing Madoggy")?;
//! let d = entry.descriptor();
//! let setup = d.setup_parameter().ok_or("missing setup menu")?;
//! let mut values: Vec<_> = d.params.iter().map(|p| p.default).collect();
//! values[setup] = d.menu_value(setup, 3).ok_or("missing 8×")? as f32;
//! let controls = Controls::Shared(&values);
//! let frames = entry.configured_latency_frames(48_000., Mode::Clean, controls)?;
//! let mut processor = entry.prepare(48_000., Mode::Clean)?;
//! processor.process_frame([0.; 2], controls)?;
//! assert_eq!(processor.latency_frames(), frames);
//! # }
//! # Ok(())
//! # }
//! ```
//!
//! Keep the index returned by `entry.descriptor().setup_parameter()` stable
//! until you can update compensation. All other settings may change every
//! frame. [Mode::Clean] and [Mode::Seeded] preserve the same result across
//! block splits for the same control timeline. A kernel can still smooth,
//! quantize or sample controls on its own clock. [Mode::Plugin] retains
//! callback timing, so splitting a block can change the sound.
//!
//! [Controls::Shared] works everywhere. Use [Controls::Independent] only
//! when [Entry::supports_independent] is true for your mode. Supply both
//! channels for every parameter and duplicate any shared values.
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
