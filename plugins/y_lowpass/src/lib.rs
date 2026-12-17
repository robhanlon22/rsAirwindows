//! YLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Lowpass, y::Filter};

airwindows_dsp::plugin!(stereo, Filter<Lowpass, true>, metadata::METADATA);

#[test]
fn impulse_response_decays_across_alternating_sample_rates() {
    airwindows_validation::checks::assert_rate_decay::<Filter<Lowpass, true>, _>(
        &[1.; 6],
        [(44_100, 4), (192_000, 1)],
        1e-06,
    );
}
