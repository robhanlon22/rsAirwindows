//! Console8ChannelHype · Airwindows (MIT)
use crate::{
    console8::{InputPlugin, Response, Tuning},
    Descriptor,
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<InputPlugin<Model>, _>("Console8ChannelHype", "rsc8ch", &[]);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.76352112;
    const RESPONSE: Response = Response::Hype;
    const DECODE: bool = false;
}
