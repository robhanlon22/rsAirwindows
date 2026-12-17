//! YLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Lowpass, y::Filter};

airwindows_dsp::plugin!(stereo, Filter<Lowpass, true>, metadata::METADATA);

#[test]
fn rate_changes_do_not_sustain_a_single_hit() {
    airwindows_validation::checks::assert_rate_decay::<Filter<Lowpass, true>, _>(
        &[1.; 6],
        [(44_100, 4), (192_000, 1)],
        1e-06,
    );
}
