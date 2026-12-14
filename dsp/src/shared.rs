// This file is shared by the test catalog and the standalone plug-in crates.
// The crate root selects which effect modules are visible to the compiler.
mod biquad;
mod bit_shift;
pub mod bypass;
mod clock;
mod delay;
mod descriptor;
mod display;
mod math;
mod mid_bump;
mod noise;
mod processor;
mod raw_quantizer;
mod reverb;

use descriptor::Menu;
pub use descriptor::{Descriptor, Parameter, VENDOR};
pub use processor::Effect;
use processor::{buffer, Kernel, Precision};
