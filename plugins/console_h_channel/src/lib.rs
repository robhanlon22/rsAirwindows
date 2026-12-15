//! ConsoleHChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    console::{h, x2},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleHChannel",
    "rschpc",
    &[
        Parameter::new("Trim", 0.25).curve(|x| (x * 4.0).trunc()),
        Parameter::new("More", 0.0),
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("CrossFd", 0.0),
        Parameter::new("Tr Freq", 0.5).unit("crush"),
        Parameter::new("Treble", 0.0),
        Parameter::new("TrCrush", 0.5),
        Parameter::new("HM Freq", 0.5),
        Parameter::new("HighMid", 0.0),
        Parameter::new("HMCrush", 0.5),
        Parameter::new("LM Freq", 0.5),
        Parameter::new("LowMid", 0.0),
        Parameter::new("LMCrush", 0.5),
        Parameter::new("Bs Freq", 0.5),
        Parameter::new("Bass", 0.0),
        Parameter::new("BsCrush", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Lowpass", 1.0).unit("fltr"),
        Parameter::new("Hipass", 0.0),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);
#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    tape: x2::Tape,
    eq: h::Equalizer,
    detector: x2::Detector,
    pan: x2::Pan,
    output: x2::Output,
}

fn encode(x: f64) -> f64 {
    if x.abs() > 1.0 {
        x.signum()
    } else if x > 0.0 {
        -((-x).ln_1p() * 1.618033988749895).exp_m1()
    } else if x < 0.0 {
        (x.ln_1p() * 1.618033988749895).exp_m1()
    } else {
        x
    }
}

impl Kernel<26> for State {
    fn reset(&mut self) {
        self.noise = Default::default();
        self.tape.reset();
        self.eq = Default::default();
        self.detector = Default::default();
        self.pan = Default::default();
        self.output = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 26],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [
            trim,
            more,
            high,
            mid,
            low,
            blend,
            treble_f,
            treble,
            treble_crush,
            high_mid_f,
            high_mid,
            high_mid_crush,
            low_mid_f,
            low_mid,
            low_mid_crush,
            bass_f,
            bass,
            bass_crush,
            threshold,
            attack,
            release,
            gate,
            lowpass,
            highpass,
            pan,
            fader,
        ] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let tape = x2::TapeSettings::new(trim, more, scale);
        self.eq.tune(
            [high, mid, low],
            blend,
            [
                [treble_f, treble, treble_crush],
                [high_mid_f, high_mid, high_mid_crush],
                [low_mid_f, low_mid, low_mid_crush],
                [bass_f, bass, bass_crush],
            ],
            sample_rate,
        );
        let dynamics = x2::Dynamics::new(threshold, attack, release, gate, scale);
        self.output.prepare(lowpass, highpass, fader, scale);
        self.pan.set(pan);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.tape.process(self.noise.input(*l, *r), &tape);
            let frame = self.eq.process(input, &dynamics);
            // ConsoleH keeps the detector running on the tape signal even at bypass.
            let peak = input[0].abs().max(input[1].abs());
            let gain = self.detector.gain(peak, &dynamics);
            let filtered = self.output.filter(frame.map(|x| x * gain), ramp);
            let output = self
                .pan
                .apply(filtered, self.output.gain(ramp), ramp)
                .map(encode);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
