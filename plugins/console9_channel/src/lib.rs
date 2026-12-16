//! Console9Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    console::{
        curve,
        strip::{LinearControl, Pan},
    },
    noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console9Channel",
    "rscn9c",
    &[Parameter::new("Pan", 0.5), Parameter::new("Fader", 0.5)],
);

#[derive(Debug, Default)]
struct State {
    pan: Pan,
    fader: LinearControl,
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
        self.pan.set(pan);
        self.fader.set(fader * 2.0);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let gain = self.fader.gain(ramp) * 0.763932022500211;
            let output = self.pan.apply(input, gain, ramp).map(curve::scaled_encode);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
