//! X2Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, clip,
    console::{buss, x2},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "X2Buss",
    "rsx2bs",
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
        Parameter::new("Fader", 0.5),
    ],
)
.with_latency(1);

#[derive(Debug)]
struct State {
    eq: x2::StandaloneEq,
    compressor: buss::IndependentCompressor,
    clippers: [clip::Lookahead; 2],
    fader: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            eq: Default::default(),
            compressor: Default::default(),
            clippers: Default::default(),
            fader: 0.5,
            noise: Default::default(),
        }
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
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
            fader,
        ] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let limits = clip::SlewLimits::clip_only3(((scale * 2.0) as u32).clamp(2, 32));
        self.eq.tune(
            [high, high_mid, low_mid, bass],
            [high_f, high_mid_f, low_mid_f, bass_f],
            sample_rate,
        );
        let windows = buss::Windows::new(threshold, scale);
        let previous = std::mem::replace(&mut self.fader, fader * 2.0);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            // The standalone VST retained the decoder only in processDoubleReplacing.
            let input = if precision.is_single() {
                input
            } else {
                input.map(buss::decode)
            };
            let filtered = self.eq.process(input);
            let [left, right] = self.compressor.process(filtered, &windows);
            let gain = ramp.between(previous, self.fader);
            let clipped = [
                self.clippers[0].slew_clip(left * gain, self.noise.left, limits),
                self.clippers[1].slew_clip(right * gain, self.noise.right, limits),
            ];
            [*l, *r] = self.noise.output_decorrelated(clipped, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DESCRIPTOR;

    #[test]
    fn rapid_cutoff_changes_on_silence_do_not_poison_the_eq() {
        for single in [false, true] {
            let mut effect = (DESCRIPTOR.create)();
            for i in 0..1536 {
                let cutoff = (i % 2) as f32;
                let params = [1.0, 1.0, 1.0, 1.0, cutoff, cutoff, cutoff, cutoff, 1.0, 0.5];
                let mut left = [0.0];
                let mut right = [0.0];
                if single {
                    effect.process_f32(44100.0, &params, &mut left, &mut right);
                } else {
                    effect.process(44100.0, &params, &mut left, &mut right);
                }
                assert!(left[0].is_finite() && right[0].is_finite(), "sample {i}");
            }
        }
    }
}
