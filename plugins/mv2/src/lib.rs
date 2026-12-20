//! MV2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::reverb::mv::Reverb;

airwindows_dsp::plugin!(stereo, Reverb, metadata::METADATA);

#[test]
fn the_dry_noise_floor_cannot_reach_the_feedback_loop() {
    use airwindows_dsp::Kernel;
    let mut state = Reverb::default();
    let mut left = [0.; 128];
    let mut right = left;
    state.render(
        airwindows_dsp::Precision::Double,
        44_100.,
        &[0., 0.5, 1., 1., 1.],
        &mut left,
        &mut right,
    );
    assert_eq!(left, [0.; 128]);
    assert_eq!(right, [0.; 128]);
}
