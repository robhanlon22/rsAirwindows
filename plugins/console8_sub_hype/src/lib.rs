//! Console8SubHype · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::console8::{InputPlugin, Response, Tuning};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::resample::Serial<InputPlugin<Model>, 0, 96000>,
    metadata::METADATA
);

struct Model;

impl Tuning for Model {
    const RESONANCE: f64 = 0.59435114;
    const RESPONSE: Response = Response::Hype;
    const DECODE: bool = true;
}
