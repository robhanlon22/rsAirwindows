//! Console8SubIn · Airwindows (MIT)
use crate::{
    console8::{InputPlugin, Response, Tuning},
    Descriptor,
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<InputPlugin<Model>, _>("Console8SubIn", "rsc8si", &[]);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.59435114;
    const RESPONSE: Response = Response::Sub;
    const DECODE: bool = true;
}
