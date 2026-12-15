//! Console8SubHype · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor,
    console8::{InputPlugin, Response, Tuning},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<InputPlugin<Model>, _>("Console8SubHype", "rsc8sh", &[]);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.59435114;
    const RESPONSE: Response = Response::Hype;
    const DECODE: bool = true;
}
