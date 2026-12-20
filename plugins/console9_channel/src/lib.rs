//! Console9Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{
        curve,
        strip::{Pan, fader_gain},
    },
    noise, ramp,
};

airwindows_dsp::plugin!(stereo, ramp::Continuous<State, 2>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [pan, fader] = params.map(f64::from);
        let gain = fader_gain(fader * 2.);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = gain * 0.763932022500211;
            let output = Pan::at_position(input, gain, pan).map(curve::scaled_encode);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
