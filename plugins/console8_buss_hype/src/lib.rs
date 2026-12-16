//! Console8BussHype · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::console8::{InputPlugin, Response, Tuning};

airwindows_dsp::plugin!(stereo, InputPlugin<Model>, metadata::METADATA);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.5;
    const RESPONSE: Response = Response::Hype;
    const DECODE: bool = true;
}
