//! Beam · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    quantize::{Dark32, Quantized, SlopeWindow},
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3, 0b100,airwindows_dsp::ramp::AfterQuiet<0b100,0,false,8>>, metadata::METADATA);

#[derive(Debug, Default)]
struct State(Quantized<Dark32>);

impl Kernel<3> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[quant, focus, derez] = params;
        let sonority = (f64::from(focus) * std::f64::consts::GOLDEN_RATIO) as f32;
        let depth = SlopeWindow::beam(rate);
        self.0.process_at(
            left,
            right,
            rate,
            [quant, derez],
            |history, sample, scale| {
                let limit = sonority.min((sample * scale.input).abs() as f32);
                history.choose(sample, scale, depth, |delta, slew| {
                    (f64::from(slew + delta).abs() - f64::from(limit)).abs() as f32
                })
            },
        );
    }
}

#[test]
fn an_isolated_step_does_not_repeat_forever() {
    use airwindows_dsp::{Kernel, Precision};
    let mut state = State::default();
    let mut l = vec![0.; 4096];
    l[0] = 0.125;
    let mut r = vec![0.; 4096];
    state.render(Precision::Double, 44_100., &[0., 0.5, 0.75], &mut l, &mut r);
    assert_eq!(l[0], 0.125);
    assert!(l[1..2049].contains(&0.125));
    assert!(l[2049..].iter().chain(&r).all(|&sample| sample == 0.));
}

#[test]
fn focus_keeps_the_half_step_tie_after_a_quiet_interval() {
    let mut state = State::default();
    let params = [0., 0.5, 0.75];
    let step = 0.125;
    let below = f64::from(0.5_f32.next_down()) * step;
    for _ in 0..4 {
        let mut l = [below; 1024];
        let mut r = [-below; 1024];
        state.render(Precision::Double, 44_100., &params, &mut l, &mut r);
        assert!(l.into_iter().chain(r).all(|x| x == 0.));
    }
    let mut tie = [0.5 * step];
    state.render(Precision::Double, 44_100., &params, &mut tie, &mut [0.]);
    assert_eq!(tie, [step]);
}
