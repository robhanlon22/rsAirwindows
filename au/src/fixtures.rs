//! Adapter tests exercise a few real processors without linking other
//! plug-ins or exporting factories from the test executable.

#[path = "../../plugins/biquad_plus/src/lib.rs"]
pub mod biquad_plus;
#[path = "../../plugins/madoggy/src/lib.rs"]
pub mod madoggy;
#[path = "../../plugins/slew4/src/lib.rs"]
pub mod slew4;
