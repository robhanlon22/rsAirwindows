//! Pear · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise,
    pear::{Cascade, Pole},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    filter: Cascade<10>,
    poles: [[Pole; 2]; 10],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[bit_frequency, poles, mix] = params;
        let shift = (10.0 - f64::from(bit_frequency) * 10.0) as i32;
        let controls = [2.0_f64.powi(-shift), 0., f64::from(mix)];
        // The original loop runs one more stage for any fractional remainder.
        let count = (poles * 10.0).ceil() as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame =
                self.filter
                    .process(&mut self.poles, [*l, *r], input, controls, count, rate);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<State, _>([0.3, 1., 1.], 1);
}
