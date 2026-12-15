//! Console8BussIn · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor,
    console8::{InputPlugin, Response, Tuning},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<InputPlugin<Model>, _>("Console8BussIn", "rsc8bi", &[]);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.5;
    const RESPONSE: Response = Response::Buss;
    const DECODE: bool = true;
}
