//! Process stereo audio in place with the Airwindows effects in [`CATALOG`].
//!
//! Each [`Descriptor`] lists the controls in processing order. Start with their
//! [defaults](Parameter::default) and use [`Descriptor::parse_display`] to
//! convert host text into normalized values.
//!
//! Create one [`Effect`] per instance before entering the audio callback.
//! Reuse it across blocks so filter histories, delays and gain ramps continue
//! where the previous block ended.
//!
//! # Examples
//!
//! Apply −20 dB of gain with rsPurestGain. This reduces both channels to
//! one tenth of their original amplitude.
//!
//! ```
//! use airwindows_dsp::CATALOG;
//!
//! let desc = CATALOG.iter()
//!     .find(|d| d.matches_name("rsPurestGain"))
//!     .ok_or("PurestGain missing from catalog")?;
//! let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
//! params[0] = desc.parse_display(0, "-20 dB").ok_or("invalid gain")? as f32;
//! let mut effect = (desc.create)();
//!
//! let mut left = [0.5; 64];
//! let mut right = [-0.5; 64];
//! effect.process(48_000.0, &params, &mut left, &mut right);
//! assert!((left[0] - 0.05).abs() < 1e-6);
//! assert!((right[0] + 0.05).abs() < 1e-6);
//! # Ok::<(), &'static str>(())
//! ```
//!
//! For a latency-compensated bypass, use [`Descriptor::configured_latency`]
//! to set the delay on [`bypass::DryDelay`]. Feed it the original audio
//! before each call to [`Effect::process`] or [`Effect::process_f32`].
#![forbid(unsafe_code)]

#[path = "shared.rs"]
mod shared;
pub use shared::*;

#[expect(
    clippy::approx_constant,
    reason = "Airwindows' rounded DSP coefficients are part of the reference sound"
)]
mod effects;
pub use effects::{CATALOG, MODULES};
