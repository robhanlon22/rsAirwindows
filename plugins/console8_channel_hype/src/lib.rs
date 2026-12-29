//! Console8ChannelHype · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::console8::{InputPlugin, Response, Tuning};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::console8::Stage<InputPlugin<Model>, 0>,
    metadata::METADATA
);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.76352112;
    const RESPONSE: Response = Response::Hype;
    const DECODE: bool = false;
}
