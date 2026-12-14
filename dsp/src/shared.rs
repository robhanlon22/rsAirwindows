// This file is shared by the test catalog and the standalone plug-in crates.
// The crate root selects which effect modules are visible to the compiler.
mod bezi;
mod biquad;
mod bit_shift;
pub mod bypass;
mod clip;
mod clock;
mod console8;
mod convolution;
mod de_rez;
mod delay;
mod descriptor;
mod display;
mod distance;
mod filters;
mod grain;
mod listening;
mod mastering;
mod math;
mod mid_bump;
mod noise;
mod plate;
mod processor;
mod ramp;
mod raw_quantizer;
mod resample;
mod reverb;
mod tape;

use descriptor::Menu;
pub use descriptor::{Descriptor, Parameter, VENDOR};
pub use processor::Effect;
use processor::{buffer, Kernel, Precision};
