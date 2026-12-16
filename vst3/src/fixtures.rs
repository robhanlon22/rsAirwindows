//! Adapter tests exercise a few real processors without linking other
//! plug-ins or exporting factories from the test executable.

#[path = "../../plugins/biquad_plus/src/lib.rs"]
pub mod biquad_plus;
#[path = "../../plugins/bit_shift_gain/src/lib.rs"]
pub mod bit_shift_gain;
#[path = "../../plugins/de_rez/src/lib.rs"]
pub mod de_rez;
#[path = "../../plugins/madoggy/src/lib.rs"]
pub mod madoggy;
#[path = "../../plugins/sample_undelay/src/lib.rs"]
pub mod sample_undelay;
#[path = "../../plugins/slew4/src/lib.rs"]
pub mod slew4;
