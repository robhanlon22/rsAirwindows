//! ConsoleHBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    console::{buss, curve, h},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleHBuss",
    "rschpb",
    &[
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Lowpass", 1.0).unit("fltr"),
        Parameter::new("Hipass", 0.0),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    cuts: buss::Cuts,
    eq: h::SmoothEq,
    compressor: buss::Compressor,
    output: buss::Output,
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, mid, low, threshold, lowpass, highpass, pan, fader] = params.map(f64::from);
        self.cuts.tune_h(highpass, lowpass, sample_rate);
        self.eq.tune([high, mid, low], sample_rate, left.len());
        let scale = math::scale(sample_rate);
        self.compressor.prepare(threshold, scale);
        self.output.prepare(pan, fader, scale);

        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let filtered = self.cuts.process_h(buss::Stage::Input, input, ramp);
            let decoded = filtered.map(curve::power_decode);
            let filtered = self.cuts.process_h(buss::Stage::Middle, decoded, ramp);
            let equalized = self.eq.process(filtered);
            let compressed = self.compressor.process(equalized);
            let filtered = self.cuts.process_h(buss::Stage::Output, compressed, ramp);
            let output = self.output.process(filtered, ramp);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DESCRIPTOR;
    #[test]
    fn alternating_active_cuts_keep_the_buss_finite() {
        let mut effect = (DESCRIPTOR.create)();
        for i in 0..1536 {
            let cutoff = if i % 2 == 0 { 0.01 } else { 0.99 };
            let params = [1.0, 1.0, 1.0, 1.0, cutoff, cutoff, 0.5, 0.5];
            let mut left = [0.0];
            let mut right = [0.0];
            effect.process(44100.0, &params, &mut left, &mut right);
            assert!(left[0].is_finite() && right[0].is_finite(), "sample {i}");
        }
    }
}
