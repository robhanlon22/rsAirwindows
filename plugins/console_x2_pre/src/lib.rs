//! ConsoleX2Pre · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, clip, console::x2, math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleX2Pre",
    "rscx2p",
    &[
        Parameter::new("Trim", 0.25).curve(|x| (x * 4.0).trunc()),
        Parameter::new("More", 0.0),
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5).unit("freq"),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Lowpass", 1.0).unit("fltr"),
        Parameter::new("Hipass", 0.0),
        Parameter::new("Fader", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    tape: x2::Tape,
    eq: x2::Equalizer,
    detectors: [x2::Detector; 2],
    output: x2::Output,
}

impl Kernel<17> for State {
    fn reset(&mut self) {
        self.noise = noise::Stereo::default();
        self.tape.reset();
        self.eq = x2::Equalizer::default();
        self.detectors = Default::default();
        self.output = x2::Output::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 17],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [
            trim,
            more,
            high,
            high_mid,
            low_mid,
            bass,
            high_f,
            high_mid_f,
            low_mid_f,
            bass_f,
            threshold,
            attack,
            release,
            gate,
            lowpass,
            highpass,
            fader,
        ] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let tape = x2::TapeSettings::new(trim, more, scale);
        self.eq.tune_pre(
            [high, high_mid, low_mid, bass],
            [high_f, high_mid_f, low_mid_f, bass_f],
            sample_rate,
        );
        let dynamics = x2::Dynamics::new(threshold, attack, release, gate, scale);
        self.output.prepare(lowpass, highpass, fader, scale);

        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.tape.process(self.noise.input(*l, *r), &tape);
            let mut frame = self.eq.process(input);

            // Pre keeps both independent detectors running on bypass.
            for (sample, detector) in frame.iter_mut().zip(&mut self.detectors) {
                let gain = detector.gain(sample.abs(), &dynamics);
                if dynamics.enabled() {
                    *sample = dynamics.boost(*sample) * gain;
                }
            }

            let filtered = self.output.filter(frame, ramp);
            let gain = self.output.gain(ramp);
            // Preserve the maximum clean trim (8x). Four EQ boosts,
            // make-up gain and fader gain can otherwise compound to
            // 4,608x before the attack detector has a level to use.
            let output = filtered.map(|x| clip::soft_limit(x * gain, 8.0));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
