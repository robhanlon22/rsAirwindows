//! ConsoleX2Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{buss, curve, x2},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    silence: airwindows_dsp::stages::StereoSilence,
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
        let [eq @ .., threshold, pan, fader] = params.map(f64::from);
        let quiet = self.silence.count_block([left, right]);
        self.eq.prepare(eq, sample_rate, left.len(), quiet);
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
