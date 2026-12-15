//! Console8SubIn · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor,
    console8::{InputPlugin, Response, Tuning},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<InputPlugin<Model>, _>("Console8SubIn", "rsc8si", &[]);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.59435114;
    const RESPONSE: Response = Response::Sub;
    const DECODE: bool = true;
}
