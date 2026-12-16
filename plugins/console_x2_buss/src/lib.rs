//! ConsoleX2Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    console::{buss, curve, x2},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleX2Buss",
    "rscx2b",
    &[
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5).unit("freq"),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    eq: x2::Equalizer,
    compressor: buss::Compressor,
    output: buss::Output,
}

impl Kernel<11> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 11],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [
            high,
            high_mid,
            low_mid,
            bass,
            high_f,
            high_mid_f,
            low_mid_f,
            bass_f,
            threshold,
            pan,
            fader,
        ] = params.map(f64::from);
        self.eq.tune(
            [high, high_mid, low_mid, bass],
            [high_f, high_mid_f, low_mid_f, bass_f],
            sample_rate,
        );
        let scale = math::scale(sample_rate);
        self.compressor.prepare(threshold, scale);
        self.output.prepare(pan, fader, scale);

        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let decoded = input.map(curve::power_decode);
            let equalized = self.eq.process(decoded);
            let compressed = self.compressor.process(equalized);
            let output = self.output.process(compressed, ramp);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
