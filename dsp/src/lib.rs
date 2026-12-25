//! Shared DSP primitives, kernel contracts and host-facing effect metadata.
//!
//! Use [`plugin!`] to bind a kernel to its [`Descriptor`] in an effect crate. Use
//! `airwindows_catalog::CATALOG` to read [`Metadata`] without loading processors.
#![forbid(unsafe_code)]

#[doc(hidden)]
pub mod adaptive_cut;
#[doc(hidden)]
pub mod air;
#[doc(hidden)]
pub mod antialias;
#[doc(hidden)]
pub mod bass;
#[doc(hidden)]
pub mod bez_eq;
#[doc(hidden)]
pub mod bezi;
#[doc(hidden)]
pub mod biquad;
#[doc(hidden)]
pub mod bit_shift;
pub mod bypass;
#[doc(hidden)]
pub mod capacitor;
#[doc(hidden)]
pub mod clip;
#[doc(hidden)]
pub mod clock;
#[doc(hidden)]
pub mod console;
#[doc(hidden)]
pub mod console8;
#[doc(hidden)]
pub mod convolution;
#[doc(hidden)]
pub mod de_rez;
#[doc(hidden)]
pub mod delay;
mod descriptor;
pub mod direct;
mod display;
#[doc(hidden)]
pub mod distance;
#[doc(hidden)]
pub mod distortion;
#[doc(hidden)]
pub mod dither;
#[doc(hidden)]
pub mod filters;
#[doc(hidden)]
pub mod gate;
#[doc(hidden)]
pub mod grain;
#[doc(hidden)]
pub mod groove;
#[doc(hidden)]
pub mod guitar;
#[doc(hidden)]
pub mod harmonics;
mod identity;
#[doc(hidden)]
pub mod linked;
#[doc(hidden)]
pub mod listening;
#[doc(hidden)]
pub mod mastering;
#[doc(hidden)]
pub mod math;
#[doc(hidden)]
pub mod mid_bump;
#[doc(hidden)]
pub mod monitor;
#[doc(hidden)]
pub mod noise;
#[doc(hidden)]
pub mod oversampling;
#[doc(hidden)]
pub mod pear;
#[doc(hidden)]
pub mod pitch;
#[doc(hidden)]
pub mod plate;
pub mod presets;
mod processor;
#[doc(hidden)]
pub mod propagation;
#[doc(hidden)]
pub mod purest;
#[doc(hidden)]
pub mod quantize;
#[doc(hidden)]
pub mod ramp;
#[doc(hidden)]
pub mod raw_quantizer;
#[doc(hidden)]
pub mod resample;
#[doc(hidden)]
pub mod reverb;
#[doc(hidden)]
pub mod ring;
#[doc(hidden)]
pub mod routing;
#[doc(hidden)]
pub mod sag;
mod shared;
#[doc(hidden)]
pub mod sinc;
#[doc(hidden)]
pub mod slew;
#[doc(hidden)]
pub mod stages;
#[doc(hidden)]
pub mod strip;
#[doc(hidden)]
pub mod tape;
mod taps;
#[doc(hidden)]
pub mod texture;
#[doc(hidden)]
pub mod variable_highpass;
#[doc(hidden)]
pub mod vinyl;

pub use descriptor::{Descriptor, Menu, Metadata, Parameter, VENDOR};
pub use processor::{Dual, Effect, Kernel, MonoKernel, Precision, Preparation, TickRun};
