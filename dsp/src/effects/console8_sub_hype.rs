//! Console8SubHype · Airwindows (MIT)
use crate::{
    Descriptor,
    console8::{InputPlugin, Response, Tuning},
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<InputPlugin<Model>, _>("Console8SubHype", "rsc8sh", &[]);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.59435114;
    const RESPONSE: Response = Response::Hype;
    const DECODE: bool = true;
}
