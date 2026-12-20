//! Dark · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::quantize::{Dark32, Quantized};

type State = Quantized<Dark32>;

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 2, 0b10,airwindows_dsp::ramp::AfterQuiet<0b10,0,false,8>>, metadata::METADATA);

#[test]
fn an_isolated_step_does_not_repeat_forever() {
    use airwindows_dsp::{Kernel, Precision};
    let mut state = State::default();
    let mut l = vec![0.; 4096];
    l[0] = 0.125;
    let mut r = vec![0.; 4096];
    state.render(Precision::Double, 44_100., &[0., 0.75], &mut l, &mut r);
    assert_eq!(l[0], 0.125);
    assert!(l[1..2049].contains(&0.125));
    assert!(l[2049..].iter().chain(&r).all(|&sample| sample == 0.));
}
