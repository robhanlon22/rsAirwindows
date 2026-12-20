//! Console8ChannelIn · Airwindows (MIT)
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
    const RESONANCE: f64 = 0.76352112;
    const RESPONSE: Response = Response::Channel;
    const DECODE: bool = false;
}

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<InputPlugin<Model>, _>(
        &[],
        [(64_000, 2), (192_000, 1)],
        1e-05,
    );
}
