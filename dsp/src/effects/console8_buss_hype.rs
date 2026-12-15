//! Console8BussHype · Airwindows (MIT)
use crate::{
    Descriptor,
    console8::{InputPlugin, Response, Tuning},
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<InputPlugin<Model>, _>("Console8BussHype", "rsc8bh", &[]);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.5;
    const RESPONSE: Response = Response::Hype;
    const DECODE: bool = true;
}
