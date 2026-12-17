//! Beam · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    quantize::{self, Dark32, Quantized, Scale},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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
        let sonority = (f64::from(focus) * 1.618033988749895) as f32;
        let scale = Scale::new(quant, derez);
        let depth = quantize::depth(rate);
        self.0.process(left, right, |history, sample| {
            let limit = sonority.min((sample * scale.input).abs() as f32);
            history.choose(sample, scale, depth, |delta, slew| {
                (f64::from(slew + delta).abs() - f64::from(limit)).abs() as f32
            })
        });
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
